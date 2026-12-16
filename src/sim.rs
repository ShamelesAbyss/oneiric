use crate::memory::{self, Experience};
use crate::model::{
    ACTION_COUNT, Cue, DreamNode, Genome, LineageRecord, Organism, RunConfig, SimStats,
    TelemetryPoint, Treatment,
};
use crate::rng::{DetRng, keyed_seed};
use crate::world::World;
use crate::{collective, counterfactual, dream, nested};
use anyhow::ensure;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Simulation {
    pub config: RunConfig,
    pub treatment: Treatment,
    pub tick: u64,
    pub world: World,
    pub population: Vec<Organism>,
    pub stats: SimStats,
    pub telemetry: Vec<TelemetryPoint>,
    pub dream_history: VecDeque<DreamNode>,
    #[serde(default)]
    pub shared_dream_history: VecDeque<crate::model::SharedDreamSession>,
    pub genealogy: Vec<LineageRecord>,
    pub executable_dream_history: VecDeque<counterfactual::Scene>,
    pub collective_history: VecDeque<collective::Scene>,
    pub nested_history: VecDeque<nested::Trial>,
    pub next_id: u64,
    pub initial_population: usize,
}

#[derive(Clone, Copy, Debug)]
struct Decision {
    action: u8,
    x: u16,
    y: u16,
}

/// Experimental residuals are detached from legacy serialized state.
pub(crate) struct CognitiveBias {
    pub scores: [f32; ACTION_COUNT],
    pub replace_global: bool,
    pub replace_recall: bool,
}

const BASAL_ENERGY: f32 = 0.10;
pub(crate) const TRACE_LIMIT: usize = 100_000;
pub(crate) const SHARED_LIMIT: usize = 20_000;
pub(crate) const LINEAGE_LIMIT: usize = 16_384;
pub(crate) const TELEMETRY_LIMIT: usize = 2_051;

fn sampling_stride(tick: u64) -> u64 {
    tick.div_ceil(2_048).max(1).next_power_of_two()
}

impl Simulation {
    pub fn new(config: RunConfig, treatment: Treatment) -> anyhow::Result<Self> {
        config.validate()?;
        let world = World::new(config.world_width, config.world_height, config.seed)?;
        let mut population = Vec::with_capacity(config.population);
        for id in 0..config.population as u64 {
            let mut rng = DetRng::new(keyed_seed(config.seed, 0, id, 0x494E_4954));
            let genome = Genome {
                exploration: 0.05 + rng.unit_f32() * 0.45,
                risk_sensitivity: 0.2 + rng.unit_f32() * 0.8,
                sociality: 0.2 + rng.unit_f32() * 0.8,
                learning_rate: 0.04 + rng.unit_f32() * 0.26,
            };
            population.push(Organism {
                id,
                parent_id: None,
                x: (rng.next_u64() % config.world_width as u64) as u16,
                y: (rng.next_u64() % config.world_height as u64) as u16,
                energy: 4.0 + rng.unit_f32() * 2.0,
                age: 0,
                genome,
                memories: Default::default(),
                q_values: [0.0; ACTION_COUNT],
                last_action: 0,
                waking_action_counts: [0; 5],
                food_collected: 0,
                threats_encountered: 0,
            });
        }
        let genealogy = population
            .iter()
            .map(|o| LineageRecord {
                id: o.id,
                parent_id: None,
                birth_tick: 0,
                death_tick: None,
            })
            .collect();
        let mut sim = Self {
            initial_population: population.len(),
            config,
            treatment,
            tick: 0,
            world,
            population,
            stats: SimStats::default(),
            telemetry: Vec::new(),
            dream_history: Default::default(),
            shared_dream_history: VecDeque::new(),
            genealogy,
            executable_dream_history: VecDeque::new(),
            collective_history: VecDeque::new(),
            nested_history: VecDeque::new(),
            next_id: 0,
        };
        sim.next_id = sim.population.len() as u64;
        sim.record_telemetry();
        Ok(sim)
    }

    pub fn step(&mut self) {
        self.step_with_cognition(None);
    }

    pub(crate) fn step_with_cognition(&mut self, cognition: Option<&BTreeMap<u64, CognitiveBias>>) {
        if self.tick >= crate::model::MAX_TICKS {
            return;
        }
        if self.population.is_empty() {
            self.tick = self.tick.saturating_add(1);
            self.world.regrow(self.tick);
            self.record_telemetry();
            return;
        }
        let now = self.tick;
        let policy = |org: &Organism| {
            decide_biased(
                org,
                &self.world,
                &self.config,
                self.treatment,
                now,
                cognition.and_then(|b| b.get(&org.id)),
            )
        };
        // Small cohorts do less work than the Rayon dispatch overhead on the measured host.
        // Both paths preserve indexed order and use exactly the same entity-keyed streams.
        let decisions: Vec<Decision> = if self.population.len() < 256 {
            self.population.iter().map(policy).collect()
        } else {
            self.population.par_iter().map(policy).collect()
        };
        for (org, decision) in self.population.iter_mut().zip(decisions) {
            org.x = decision.x;
            org.y = decision.y;
            org.age = org.age.saturating_add(1);
            org.last_action = decision.action;
            org.waking_action_counts[decision.action as usize] += 1;
            let cell = self.world.index(org.x, org.y);
            let observation = Some(crate::model::WakingObservation {
                x: org.x,
                y: org.y,
                food: self.world.food[cell],
                hazard: self.world.hazard[cell],
            });
            org.energy -= BASAL_ENERGY;
            let mut reward = -BASAL_ENERGY;
            if self.world.food[cell] >= 0.12 {
                self.world.food[cell] -= 0.12;
                org.energy += 0.72;
                org.food_collected += 1;
                self.stats.food_units += 1;
                reward += 1.0;
                if self.treatment.trace_storage {
                    memory::encode(
                        org,
                        Experience {
                            cue: Cue::Resource,
                            action: decision.action,
                            valence: 1.0,
                            salience: 0.75,
                            tick: now,
                            observation,
                            source_id: org.id,
                            symbol: Cue::Resource.symbol_code() * 8 + decision.action as u16,
                        },
                        &self.config,
                    );
                }
            } else {
                if self.treatment.trace_storage {
                    memory::encode(
                        org,
                        Experience {
                            cue: Cue::Scarcity,
                            action: decision.action,
                            valence: -0.15,
                            salience: 0.28,
                            tick: now,
                            observation,
                            source_id: org.id,
                            symbol: Cue::Scarcity.symbol_code() * 8 + decision.action as u16,
                        },
                        &self.config,
                    );
                }
            }
            let mut hazard_rng =
                DetRng::new(keyed_seed(self.config.seed, now, org.id, 0x4841_5A41_5244));
            if hazard_rng.unit_f32() < self.world.hazard[cell] * 0.35 {
                org.energy -= 1.35;
                org.threats_encountered += 1;
                self.stats.threat_events += 1;
                reward -= 1.0;
                if self.treatment.trace_storage {
                    memory::encode(
                        org,
                        Experience {
                            cue: Cue::Threat,
                            action: decision.action,
                            valence: -1.0,
                            salience: 1.0,
                            tick: now,
                            observation,
                            source_id: org.id,
                            symbol: Cue::Threat.symbol_code() * 8 + decision.action as u16,
                        },
                        &self.config,
                    );
                }
            }
            if self.treatment.learning {
                let q = &mut org.q_values[decision.action as usize];
                *q = (*q + org.genome.learning_rate * (reward - *q)).clamp(-4.0, 4.0);
            }
            org.energy = org.energy.clamp(-4.0, 16.0);
            memory::decay(org);
        }
        let dead_ids: Vec<u64> = self
            .population
            .iter()
            .filter(|o| o.energy <= 0.0 || o.age >= 2_000)
            .map(|o| o.id)
            .collect();
        for id in &dead_ids {
            if let Ok(index) = self.genealogy.binary_search_by_key(id, |r| r.id) {
                self.genealogy[index].death_tick = Some(now + 1);
            }
        }
        self.population.retain(|o| o.energy > 0.0 && o.age < 2_000);
        self.stats.deaths += dead_ids.len() as u64;

        self.tick = self.tick.saturating_add(1);
        if self.population.is_empty() {
            self.stats.extinction_tick = Some(self.tick);
        }
        if self.treatment.active().solo_replay
            && self.tick.is_multiple_of(self.config.dream_interval.max(1))
        {
            for org in &mut self.population {
                if self.config.dream_mode == counterfactual::DreamMode::Replay {
                    let report = dream::replay(
                        org,
                        self.tick,
                        &self.config,
                        self.treatment,
                        &mut self.stats,
                    );
                    let excess =
                        (self.dream_history.len() + report.trace.len()).saturating_sub(TRACE_LIMIT);
                    self.dream_history.drain(0..excess);
                    self.dream_history.extend(report.trace);
                } else if let Some(scene) = counterfactual::execute(
                    org,
                    &self.world,
                    self.tick,
                    &self.config,
                    self.treatment.active().solo_replay_updates,
                ) {
                    self.stats.executable_scenes += 1;
                    self.stats.executable_steps += (2 * counterfactual::HORIZON) as u64;
                    self.stats.scene_consolidations += u64::from(scene.applied_delta > 0.0);
                    if let Some(trial) = nested::execute(
                        &scene,
                        org,
                        &self.config,
                        &self.world,
                        self.treatment.active().solo_replay_updates,
                    ) {
                        self.stats.nested_trials += 1;
                        self.stats.nested_layers += trial.layers.len() as u64;
                        self.stats.nested_decisions += u64::from(trial.decisions);
                        self.stats.nested_consolidations += u64::from(trial.applied_delta > 0.0);
                        nested::record(&mut self.nested_history, trial);
                    }
                    counterfactual::retain_recent(&mut self.executable_dream_history, scene);
                }
            }
            let legacy = self.config.shared_mode == collective::SharedMode::Replay;
            let roster_treatment = Treatment {
                learning: legacy && self.treatment.learning,
                ..self.treatment
            };
            let shared_sessions = crate::shared_dream::compose(
                &mut self.population,
                self.tick,
                &self.config,
                roster_treatment,
            );
            if !legacy && !shared_sessions.is_empty() {
                let index: BTreeMap<_, _> = self
                    .population
                    .iter()
                    .enumerate()
                    .map(|(i, o)| (o.id, i))
                    .collect();
                for roster in &shared_sessions {
                    if let Some(scene) = collective::execute(
                        &mut self.population,
                        &index,
                        &self.world,
                        roster,
                        &self.config,
                        self.treatment.active().shared_scene_updates,
                    ) {
                        self.stats.collective_scenes += 1;
                        self.stats.collective_steps +=
                            (scene.participants.len() * counterfactual::HORIZON) as u64;
                        self.stats.collective_contested_cells += u64::from(scene.contested_cells);
                        self.stats.collective_trace_transfers +=
                            scene.direct_transfers.len() as u64;
                        self.stats.collective_consolidations += scene
                            .participants
                            .iter()
                            .filter(|p| p.applied_delta > 0.0)
                            .count()
                            as u64;
                        collective::record(&mut self.collective_history, scene);
                    }
                }
            }
            self.stats.shared_dream_sessions += shared_sessions.len() as u64;
            self.stats.shared_dream_participants += shared_sessions
                .iter()
                .map(|session| session.participant_ids.len() as u64)
                .sum::<u64>();
            self.stats.shared_dream_fragments += shared_sessions
                .iter()
                .map(|session| session.fragments.len() as u64)
                .sum::<u64>();
            let excess = (self.shared_dream_history.len() + shared_sessions.len())
                .saturating_sub(SHARED_LIMIT);
            self.shared_dream_history.drain(0..excess);
            self.shared_dream_history.extend(shared_sessions);
        }
        if self.treatment.active().waking_exchange
            && self
                .tick
                .is_multiple_of(self.config.exchange_interval.max(1))
        {
            self.exchange_memories();
        }
        if self.tick.is_multiple_of(30) {
            self.reproduce();
        }
        self.world.regrow(self.tick);
        self.record_telemetry();
    }

    fn exchange_memories(&mut self) {
        if !self.treatment.trace_storage {
            return;
        }
        let donors: Vec<(u64, u16, u16, f32, Option<crate::model::Memory>)> = self
            .population
            .iter()
            .map(|o| {
                (
                    o.id,
                    o.x,
                    o.y,
                    o.genome.sociality,
                    o.memories.back().cloned(),
                )
            })
            .collect();
        let mut copies = Vec::new();
        for (receiver_idx, receiver) in self.population.iter().enumerate() {
            let candidate = donors
                .iter()
                .enumerate()
                .filter_map(|(idx, d)| {
                    if idx == receiver_idx || d.4.is_none() || d.3 < 0.25 {
                        return None;
                    }
                    let dx = receiver
                        .x
                        .abs_diff(d.1)
                        .min(self.config.world_width - receiver.x.abs_diff(d.1));
                    let dy = receiver
                        .y
                        .abs_diff(d.2)
                        .min(self.config.world_height - receiver.y.abs_diff(d.2));
                    let distance = dx as u32 + dy as u32;
                    (distance <= 6).then_some((distance, d.0, idx))
                })
                .min();
            if let Some((_, _, donor_idx)) = candidate
                && let Some(memory) = donors[donor_idx].4.clone()
            {
                copies.push((receiver_idx, memory));
            }
        }
        let cap = self.config.memory_capacity;
        let cfg = RunConfig {
            memory_capacity: cap,
            ..self.config.clone()
        };
        for (receiver_idx, memory) in copies {
            if memory::insert_transferred(&mut self.population[receiver_idx], memory, &cfg) {
                self.stats.exchange_copies += 1;
            }
        }
    }

    fn reproduce(&mut self) {
        let cap = self
            .initial_population
            .saturating_mul(4)
            .max(self.initial_population);
        if self.population.len() >= cap {
            return;
        }
        let mut children = Vec::new();
        let current_len = self.population.len();
        for parent in &mut self.population {
            if current_len + children.len() >= cap {
                break;
            }
            if parent.energy < 8.0 {
                continue;
            }
            let mut rng = DetRng::new(keyed_seed(
                self.config.seed,
                self.tick,
                parent.id,
                0x0052_4550_524F,
            ));
            if rng.unit_f32() > 0.035 {
                continue;
            }
            parent.energy -= 3.4;
            let mutate =
                |v: f32, r: &mut DetRng| (v + (r.unit_f32() - 0.5) * 0.08).clamp(0.01, 1.0);
            let genome = Genome {
                exploration: mutate(parent.genome.exploration, &mut rng),
                risk_sensitivity: mutate(parent.genome.risk_sensitivity, &mut rng),
                sociality: mutate(parent.genome.sociality, &mut rng),
                learning_rate: (parent.genome.learning_rate + (rng.unit_f32() - 0.5) * 0.024)
                    .clamp(0.01, 1.0),
            };
            let id = self.next_id;
            self.next_id += 1;
            children.push(Organism {
                id,
                parent_id: Some(parent.id),
                x: parent.x,
                y: parent.y,
                energy: 3.4,
                age: 0,
                genome,
                memories: Default::default(),
                q_values: [0.0; ACTION_COUNT],
                last_action: 0,
                waking_action_counts: [0; 5],
                food_collected: 0,
                threats_encountered: 0,
            });
            self.genealogy.push(LineageRecord {
                id,
                parent_id: Some(parent.id),
                birth_tick: self.tick,
                death_tick: None,
            });
            self.stats.births += 1;
        }
        self.population.extend(children);
        self.trim_genealogy();
    }

    fn trim_genealogy(&mut self) {
        if self.genealogy.len() > LINEAGE_LIMIT {
            // Batch retirement to amortize compaction and retain all living organisms.
            // Older dead parents can be absent from the retained view.
            let mut retire = self.genealogy.len() - LINEAGE_LIMIT * 3 / 4;
            self.genealogy.retain(|record| {
                if retire > 0 && record.death_tick.is_some() {
                    retire -= 1;
                    return false;
                }
                true
            });
        }
    }

    pub fn omitted_lineage_records(&self) -> u64 {
        self.next_id.saturating_sub(self.genealogy.len() as u64)
    }

    fn record_telemetry(&mut self) {
        let stride = sampling_stride(self.tick);
        let extinction = self.stats.extinction_tick;
        if let Some(previous) = self.tick.checked_sub(1) {
            if stride != sampling_stride(previous) {
                self.telemetry
                    .retain(|p| p.tick.is_multiple_of(stride) || Some(p.tick) == extinction);
            } else if !previous.is_multiple_of(stride) && Some(previous) != extinction {
                self.telemetry.pop();
            }
        }
        let mean_energy = if self.population.is_empty() {
            0.0
        } else {
            self.population.iter().map(|o| o.energy).sum::<f32>() / self.population.len() as f32
        };
        self.telemetry.push(crate::model::TelemetryPoint {
            tick: self.tick,
            population: self.population.len() as u32,
            mean_energy,
            food_units: self.stats.food_units,
            threat_events: self.stats.threat_events,
            dream_nodes: self.stats.dream_nodes,
            exchange_copies: self.stats.exchange_copies,
            shared_dream_sessions: self.stats.shared_dream_sessions,
            shared_dream_participants: self.stats.shared_dream_participants,
        });
    }

    pub fn snapshot_counts(&self) -> (usize, usize, usize) {
        (
            self.population.len(),
            self.population.iter().map(|o| o.memories.len()).sum(),
            self.world.food.len(),
        )
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        self.config.validate()?;
        ensure!(
            self.tick <= crate::model::MAX_TICKS,
            "checkpoint tick exceeds the safety limit"
        );
        ensure!(
            self.initial_population == self.config.population
                && self.next_id
                    == (self.initial_population as u64).saturating_add(self.stats.births)
                && self.next_id
                    <= (self.initial_population as u64)
                        + (self.initial_population as u64) * 4 * (self.tick / 30),
            "invalid founder or birth counters"
        );
        ensure!(
            self.world.width == self.config.world_width
                && self.world.height == self.config.world_height
                && self.world.seed == self.config.seed,
            "world does not match configuration"
        );
        ensure!(
            self.world.food.len() == self.world.width as usize * self.world.height as usize,
            "world food layer size mismatch"
        );
        ensure!(
            self.world.hazard.len() == self.world.food.len(),
            "world hazard layer size mismatch"
        );
        ensure!(
            self.population.len()
                <= self
                    .initial_population
                    .saturating_mul(4)
                    .max(self.initial_population),
            "population exceeds configured cap"
        );
        ensure!(
            self.world.food.iter().all(|v| (0.0..=1.0).contains(v))
                && self.world.hazard.iter().all(|v| (0.0..=0.2).contains(v)),
            "invalid world layer value"
        );
        ensure!(
            self.genealogy.len() <= LINEAGE_LIMIT
                && self.genealogy.windows(2).all(|w| w[0].id < w[1].id)
                && self.genealogy.iter().all(|r| r.id < self.next_id
                    && r.birth_tick <= self.tick
                    && r.parent_id.is_none_or(|p| p < r.id)
                    && r.death_tick
                        .is_none_or(|d| (r.birth_tick..=self.tick).contains(&d))),
            "invalid lineage history"
        );
        ensure!(
            self.telemetry.len() <= TELEMETRY_LIMIT
                && self.telemetry.first().is_some_and(|p| p.tick == 0)
                && self.telemetry.last().is_some_and(|p| p.tick == self.tick)
                && self.telemetry.windows(2).all(|w| w[0].tick < w[1].tick),
            "invalid telemetry history"
        );
        if let Some(at) = self.stats.extinction_tick {
            ensure!(
                self.population.is_empty()
                    && self
                        .telemetry
                        .iter()
                        .any(|p| p.tick == at && p.population == 0),
                "extinction must retain its exact terminal observation"
            );
        }
        let mut living_ids = BTreeSet::new();
        for o in &self.population {
            let lineage = self.genealogy.binary_search_by_key(&o.id, |r| r.id).ok();
            ensure!(
                living_ids.insert(o.id)
                    && lineage.is_some_and(|i| {
                        let record = &self.genealogy[i];
                        record.death_tick.is_none() && record.parent_id == o.parent_id
                    }),
                "duplicate organism ID or missing living lineage"
            );
            ensure!(
                o.x < self.world.width && o.y < self.world.height,
                "organism outside world bounds"
            );
            ensure!(
                o.memories.len() <= self.config.memory_capacity,
                "organism memory exceeds configured capacity"
            );
            ensure!(
                (0.0..=16.0).contains(&o.energy)
                    && [
                        o.genome.exploration,
                        o.genome.risk_sensitivity,
                        o.genome.sociality,
                        o.genome.learning_rate
                    ]
                    .iter()
                    .all(|v| (0.0..=1.0).contains(v))
                    && o.q_values.iter().all(|v| (-4.0..=4.0).contains(v))
                    && (o.last_action as usize) < ACTION_COUNT
                    && o.waking_action_counts
                        .iter()
                        .map(|&n| u64::from(n))
                        .sum::<u64>()
                        == u64::from(o.age)
                    && o.memories.iter().all(|m| (m.action as usize) < ACTION_COUNT
                        && m.valence.is_finite()
                        && m.salience.is_finite()
                        && m.created_tick <= self.tick
                        && m.observation.is_none_or(|obs| obs.valid(&self.config))),
                "invalid organism energy, genome, action or learning state"
            );
            ensure!(
                self.treatment.trace_storage || o.memories.is_empty(),
                "trace-storage-off treatment contains episodic memories"
            );
        }
        ensure!(
            self.dream_history.len() <= TRACE_LIMIT
                && self.shared_dream_history.len() <= SHARED_LIMIT,
            "dream history exceeds configured safety cap"
        );
        ensure!(
            self.executable_dream_history.len() <= counterfactual::RETAINED_SCENES
                && self
                    .executable_dream_history
                    .iter()
                    .all(|scene| scene.valid(&self.config, self.tick)),
            "invalid executable dream history"
        );
        ensure!(
            self.collective_history.len() <= collective::HISTORY_LIMIT
                && self
                    .collective_history
                    .iter()
                    .all(|scene| scene.valid(&self.config, self.tick)),
            "invalid collective dream history"
        );
        ensure!(
            self.nested_history.len() <= nested::HISTORY_LIMIT
                && self
                    .nested_history
                    .iter()
                    .all(|trial| trial.valid(&self.config, self.tick)),
            "invalid nested dream history"
        );
        for session in &self.shared_dream_history {
            ensure!(
                session.fragments.len() <= self.config.dream_node_budget.min(8),
                "shared dream exceeds configured fragment budget"
            );
            ensure!(
                (2..=4).contains(&session.participant_ids.len()),
                "shared dream must record between two and four participants"
            );
        }
        Ok(())
    }
}

fn decide(
    org: &Organism,
    world: &World,
    config: &RunConfig,
    treatment: Treatment,
    tick: u64,
) -> Decision {
    decide_biased(org, world, config, treatment, tick, None)
}

fn decide_biased(
    org: &Organism,
    world: &World,
    config: &RunConfig,
    treatment: Treatment,
    tick: u64,
    bias: Option<&CognitiveBias>,
) -> Decision {
    // Action order is stable: stay, north, east, south, west. Fixed tie-breaking plus keyed noise
    // make decisions independent of Rayon execution order and thread count.
    let w = world.width;
    let h = world.height;
    let options = [
        (org.x, org.y),
        (org.x, (org.y + h - 1) % h),
        ((org.x + 1) % w, org.y),
        (org.x, (org.y + 1) % h),
        ((org.x + w - 1) % w, org.y),
    ];
    let mut rng = DetRng::new(keyed_seed(config.seed, tick, org.id, 0x4143_5449_4F4E));
    let mut best = Decision {
        action: 0,
        x: org.x,
        y: org.y,
    };
    let mut best_score = f32::NEG_INFINITY;
    for (action, &(x, y)) in options.iter().enumerate() {
        let idx = world.index(x, y);
        let food = world.food[idx];
        let hazard = world.hazard[idx];
        let cue = if hazard > 0.10 {
            Cue::Threat
        } else if food > 0.46 {
            Cue::Resource
        } else {
            Cue::Scarcity
        };
        let mut score = food * 1.8 - hazard * (1.8 + org.genome.risk_sensitivity * 3.5);
        if action != 0 {
            score -= 0.045;
        }
        if treatment.active().reward_learning && !bias.is_some_and(|b| b.replace_global) {
            score += org.q_values[action] * 0.35;
        }
        if treatment.active().trace_recall && !bias.is_some_and(|b| b.replace_recall) {
            let recalled = memory::recall(org, cue, tick);
            score += recalled.action_bias[action] * 0.08;
        }
        if let Some(bias) = bias {
            score += bias.scores[action];
        }
        score += (rng.unit_f32() - 0.5) * org.genome.exploration * 0.3;
        if score > best_score {
            best_score = score;
            best = Decision {
                action: action as u8,
                x,
                y,
            };
        }
    }
    best
}

pub(crate) fn cognitive_action(
    org: &Organism,
    world: &World,
    config: &RunConfig,
    treatment: Treatment,
    tick: u64,
    bias: Option<&CognitiveBias>,
) -> (u8, u16, u16) {
    let d = decide_biased(org, world, config, treatment, tick, bias);
    (d.action, d.x, d.y)
}

/// Evaluate the real waking policy without mutating the organism or arena.
pub(crate) fn probe_action(
    org: &Organism,
    world: &World,
    config: &RunConfig,
    tick: u64,
) -> (u8, u16, u16) {
    let d = decide(org, world, config, crate::model::FACTORIAL_ARMS[1], tick);
    (d.action, d.x, d.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FACTORIAL_ARMS;

    #[test]
    fn basal_cost_depletes_energy_and_extinction_keeps_its_timestamp() {
        let cfg = RunConfig {
            population: 1,
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg, FACTORIAL_ARMS[0]).unwrap();
        sim.world.food.fill(0.0);
        sim.world.hazard.fill(0.0);
        sim.population[0].energy = 0.15;
        sim.step();
        assert!((sim.population[0].energy - 0.05).abs() < 1e-6);
        sim.world.food.fill(0.0);
        sim.step();
        assert_eq!(sim.stats.extinction_tick, Some(2));
        assert_eq!(sim.genealogy[0].death_tick, Some(2));
        sim.step();
        assert_eq!(sim.stats.extinction_tick, Some(2));
        assert_eq!(
            sim.telemetry
                .iter()
                .map(|p| p.population)
                .collect::<Vec<_>>(),
            [1, 1, 0, 0]
        );
        assert_eq!(sim.telemetry.last().unwrap().tick, 3);
    }

    #[test]
    fn telemetry_downsampling_preserves_founder_extinction_and_current_tick() {
        let cfg = RunConfig {
            population: 1,
            world_width: 4,
            world_height: 4,
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg, FACTORIAL_ARMS[0]).unwrap();
        sim.population[0].energy = 0.01;
        sim.world.food.fill(0.0);
        sim.world.hazard.fill(0.0);
        for _ in 0..9_007 {
            sim.step();
        }
        assert_eq!(sim.stats.extinction_tick, Some(1));
        assert_eq!(sim.telemetry[0].tick, 0);
        assert_eq!(sim.telemetry[1].tick, 1);
        assert_eq!(sim.telemetry.last().unwrap().tick, 9_007);
        assert!(sim.telemetry.len() <= TELEMETRY_LIMIT);
        assert!(
            sim.telemetry[2..sim.telemetry.len() - 1]
                .iter()
                .all(|p| p.tick.is_multiple_of(8))
        );
        sim.validate().unwrap();
    }

    #[test]
    fn genealogy_retirement_preserves_live_ids_and_counts_omitted_records() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 2,
                ..Default::default()
            },
            FACTORIAL_ARMS[0],
        )
        .unwrap();
        sim.genealogy
            .extend((2..=LINEAGE_LIMIT as u64).map(|id| LineageRecord {
                id,
                parent_id: Some(0),
                birth_tick: 1,
                death_tick: Some(2),
            }));
        sim.next_id = sim.genealogy.len() as u64;
        sim.trim_genealogy();
        assert_eq!(sim.genealogy.len(), LINEAGE_LIMIT * 3 / 4);
        assert_eq!(sim.genealogy[0].id, 0);
        assert_eq!(sim.genealogy[1].id, 1);
        assert_eq!(
            sim.omitted_lineage_records(),
            (LINEAGE_LIMIT / 4 + 1) as u64
        );
        assert!(sim.genealogy.windows(2).all(|w| w[0].id < w[1].id));
    }

    #[test]
    fn malformed_initial_population_dimensions_and_duplicate_ids_are_rejected() {
        let config = RunConfig {
            population: usize::MAX,
            ..Default::default()
        };
        assert!(Simulation::new(config, FACTORIAL_ARMS[0]).is_err());
        let mut sim = Simulation::new(RunConfig::default(), FACTORIAL_ARMS[0]).unwrap();
        sim.world.width = 0;
        assert!(sim.validate().is_err());
        sim.world.width = sim.config.world_width;
        sim.population[1].id = sim.population[0].id;
        assert!(sim.validate().is_err());
    }

    #[test]
    fn inherited_learning_rate_stays_close_to_parent() {
        let cfg = RunConfig {
            population: 1,
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg, FACTORIAL_ARMS[0]).unwrap();
        sim.population[0].genome.learning_rate = 0.27;
        sim.population[0].energy = 16.0;
        sim.tick = (1..10_000)
            .find(|&tick| {
                let mut rng = DetRng::new(keyed_seed(sim.config.seed, tick, 0, 0x0052_4550_524F));
                rng.unit_f32() <= 0.035
            })
            .unwrap();
        sim.reproduce();
        assert_eq!(sim.population.len(), 2);
        let inherited = sim.population[1].genome.learning_rate;
        assert!((inherited - 0.27).abs() <= 0.01201, "{inherited}");
    }

    #[test]
    fn same_seed_yields_same_parallel_snapshot_and_trace() {
        let cfg = RunConfig {
            ticks: 80,
            population: 24,
            ..Default::default()
        };
        let mut a = Simulation::new(cfg.clone(), FACTORIAL_ARMS[15]).unwrap();
        let mut b = Simulation::new(cfg, FACTORIAL_ARMS[15]).unwrap();
        for _ in 0..80 {
            a.step();
            b.step();
        }
        assert_eq!(a.tick, b.tick);
        assert_eq!(
            a.telemetry
                .iter()
                .map(|p| (p.population, p.food_units, p.dream_nodes))
                .collect::<Vec<_>>(),
            b.telemetry
                .iter()
                .map(|p| (p.population, p.food_units, p.dream_nodes))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            a.population.iter().map(|o| o.id).collect::<Vec<_>>(),
            b.population.iter().map(|o| o.id).collect::<Vec<_>>()
        );
        a.validate().unwrap();
    }

    #[test]
    fn rayon_thread_count_does_not_change_serialized_state() {
        let cfg = RunConfig {
            seed: 713,
            ticks: 120,
            population: 256,
            ..Default::default()
        };
        let one_worker = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap();
        let four_workers = rayon::ThreadPoolBuilder::new()
            .num_threads(4)
            .build()
            .unwrap();
        let mut a = Simulation::new(cfg.clone(), FACTORIAL_ARMS[15]).unwrap();
        let mut b = Simulation::new(cfg, FACTORIAL_ARMS[15]).unwrap();
        one_worker.install(|| {
            for _ in 0..120 {
                a.step();
            }
        });
        four_workers.install(|| {
            for _ in 0..120 {
                b.step();
            }
        });
        assert_eq!(
            serde_json::to_vec(&a).unwrap(),
            serde_json::to_vec(&b).unwrap()
        );
    }

    #[test]
    fn controls_disable_only_the_named_mechanism() {
        let mut sim = Simulation::new(
            RunConfig {
                ticks: 1,
                population: 20,
                ..Default::default()
            },
            FACTORIAL_ARMS[0],
        )
        .unwrap();
        for _ in 0..20 {
            sim.step();
        }
        assert_eq!(sim.stats.dream_sessions, 0);
        assert_eq!(sim.stats.exchange_copies, 0);
        assert!(sim.population.iter().all(|o| o.q_values == [0.0; 5]));
        assert!(sim.population.iter().any(|o| !o.memories.is_empty()));
    }

    #[test]
    fn shared_dreams_are_distinct_from_waking_memory_exchange() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 16,
                dream_interval: 1,
                ..Default::default()
            },
            FACTORIAL_ARMS[12],
        )
        .unwrap();
        for organism in &mut sim.population {
            organism.genome.sociality = 0.8;
        }
        sim.population[0].x = 3;
        sim.population[0].y = 3;
        sim.population[1].x = 4;
        sim.population[1].y = 3;

        sim.step();

        assert!(sim.stats.shared_dream_sessions > 0);
        assert!(!sim.shared_dream_history.is_empty());
        assert!(sim.stats.shared_dream_participants >= 2);
        assert_eq!(sim.stats.exchange_copies, 0);
        assert_eq!(
            sim.stats.shared_dream_sessions as usize,
            sim.shared_dream_history.len()
        );
        sim.validate().unwrap();
        let checkpoint = serde_json::to_vec(&sim).unwrap();
        let restored: Simulation = serde_json::from_slice(&checkpoint).unwrap();
        assert_eq!(
            restored.shared_dream_history.len(),
            sim.shared_dream_history.len()
        );
        assert_eq!(
            restored.shared_dream_history[0].id,
            sim.shared_dream_history[0].id
        );
        restored.validate().unwrap();
    }

    #[test]
    fn trace_storage_off_blocks_memory_mechanisms_but_keeps_reward_learning() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 20,
                dream_interval: 1,
                exchange_interval: 1,
                ..Default::default()
            },
            FACTORIAL_ARMS[31],
        )
        .unwrap();
        for organism in &mut sim.population {
            organism.genome.sociality = 0.8;
        }
        for _ in 0..20 {
            sim.step();
        }

        assert!(sim.population.iter().all(|o| o.memories.is_empty()));
        assert_eq!(sim.stats.dream_sessions, 0);
        assert_eq!(sim.stats.dream_nodes, 0);
        assert_eq!(sim.stats.exchange_copies, 0);
        assert_eq!(sim.stats.shared_dream_sessions, 0);
        assert!(sim.shared_dream_history.is_empty());
        assert!(sim.population.iter().any(|o| o.q_values != [0.0; 5]));
        sim.validate().unwrap();
    }

    #[test]
    fn matched_no_trace_and_stored_unretrieved_arms_share_ecological_trajectory() {
        let config = RunConfig {
            seed: 5_203,
            population: 24,
            ..Default::default()
        };
        let mut no_trace = Simulation::new(config.clone(), FACTORIAL_ARMS[16]).unwrap();
        let mut stored_unretrieved = Simulation::new(config, FACTORIAL_ARMS[0]).unwrap();
        for _ in 0..40 {
            no_trace.step();
            stored_unretrieved.step();
        }

        assert!(no_trace.population.iter().all(|o| o.memories.is_empty()));
        assert!(
            stored_unretrieved
                .population
                .iter()
                .any(|o| !o.memories.is_empty())
        );
        assert!(no_trace.population.iter().all(|o| o.q_values == [0.0; 5]));
        assert!(
            stored_unretrieved
                .population
                .iter()
                .all(|o| o.q_values == [0.0; 5])
        );
        assert_eq!(
            no_trace
                .population
                .iter()
                .map(|o| (o.id, o.x, o.y, o.energy))
                .collect::<Vec<_>>(),
            stored_unretrieved
                .population
                .iter()
                .map(|o| (o.id, o.x, o.y, o.energy))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn trace_storage_off_blocks_even_preexisting_exchange_candidates() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 2,
                ..Default::default()
            },
            FACTORIAL_ARMS[18],
        )
        .unwrap();
        sim.population[0].memories.push_back(crate::model::Memory {
            id: 1,
            cue: Cue::Resource,
            action: 2,
            valence: 1.0,
            salience: 1.0,
            created_tick: 0,
            observation: None,
            source_id: 0,
            symbol: Cue::Resource.symbol_code() * 8 + 2,
        });

        sim.exchange_memories();

        assert_eq!(sim.stats.exchange_copies, 0);
        assert!(sim.population[1].memories.is_empty());
    }
}

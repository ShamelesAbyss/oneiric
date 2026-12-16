//! Explicitly versioned experimental wrapper; the legacy Simulation and its envelope remain unchanged.
use crate::{
    hippocampus::{Budget, Key, Store},
    model::{FACTORIAL_ARMS, Organism, RunConfig, WakingObservation},
    rng::{DetRng, keyed_seed},
    sim::{CognitiveBias, Simulation},
    world::World,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};
pub const MODEL: &str = "oneiric-noctilucent-hippocampus-prometheus-1";
pub const INPUTS: usize = 8;
pub const INPUT_NAMES: [&str; INPUTS] = [
    "bias",
    "candidate food",
    "candidate hazard / 0.2",
    "energy / 16",
    "spatial association",
    "previous reward / 2",
    "neighbors / 4",
    "repeat previous action",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
pub enum MemoryMode {
    Legacy,
    Hierarchical,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
pub enum Controller {
    Global,
    Contextual,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub memory: MemoryMode,
    pub controller: Controller,
    pub plasticity: bool,
    pub displaced_retrieval: bool,
    pub budget: Budget,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            memory: MemoryMode::Hierarchical,
            controller: Controller::Contextual,
            plasticity: true,
            displaced_retrieval: false,
            budget: Budget::default(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brain {
    pub owner: u64,
    pub memory: Store,
    pub weights: [[f32; INPUTS]; 5],
    pub inputs: [[f32; INPUTS]; 5],
    pub predictions: [f32; 5],
    pub chosen_action: u8,
    pub decision_tick: Option<u64>,
    pub measured_reward: Option<f32>,
    pub previous_reward: f32,
    pub squared_error_sum: f64,
    pub prediction_count: u64,
    pub learning_updates: u64,
    pub visible_keys: Vec<Key>,
}
impl Brain {
    pub fn new(owner: u64, seed: u64) -> Self {
        let mut rng = DetRng::new(keyed_seed(seed, 0, owner, 0x5052_4f4d));
        Self {
            owner,
            memory: Store::default(),
            weights: std::array::from_fn(|_| {
                std::array::from_fn(|_| (rng.unit_f32() - 0.5) * 0.02)
            }),
            inputs: [[0.0; INPUTS]; 5],
            predictions: [0.0; 5],
            chosen_action: 0,
            decision_tick: None,
            measured_reward: None,
            previous_reward: 0.0,
            squared_error_sum: 0.0,
            prediction_count: 0,
            learning_updates: 0,
            visible_keys: Vec::new(),
        }
    }
    pub fn sense(
        &self,
        org: &Organism,
        world: &World,
        population: &[Organism],
        tick: u64,
        cfg: &Config,
    ) -> [[f32; INPUTS]; 5] {
        let neighbors = population
            .iter()
            .filter(|o| o.id != org.id && distance(org, o, world) <= 6)
            .count()
            .min(4) as f32
            / 4.0;
        std::array::from_fn(|a| {
            let (x, y) = destination(org.x, org.y, a as u8, world);
            let obs = WakingObservation {
                x,
                y,
                food: world.food_at(x, y),
                hazard: world.hazard_at(x, y),
            };
            let spatial = if cfg.memory == MemoryMode::Hierarchical {
                self.memory
                    .retrieve(obs, tick, cfg.displaced_retrieval, world.width)
            } else {
                0.0
            };
            [
                1.0,
                obs.food,
                obs.hazard * 5.0,
                org.energy.clamp(0.0, 16.0) / 16.0,
                spatial.clamp(-1.0, 1.0),
                (self.previous_reward / 2.0).clamp(-1.0, 1.0),
                neighbors,
                if org.last_action == a as u8 { 1.0 } else { 0.0 },
            ]
        })
    }
    pub fn predict(&self, inputs: &[[f32; INPUTS]; 5]) -> [f32; 5] {
        std::array::from_fn(|a| {
            self.weights[a]
                .iter()
                .zip(inputs[a])
                .map(|(w, x)| w * x)
                .sum::<f32>()
                .clamp(-4.0, 4.0)
        })
    }
    pub(crate) fn bias(&self, inputs: &[[f32; INPUTS]; 5], cfg: &Config) -> Option<CognitiveBias> {
        if cfg.memory == MemoryMode::Legacy && cfg.controller == Controller::Global {
            return None;
        }
        let predictions = self.predict(inputs);
        Some(CognitiveBias {
            replace_global: cfg.controller == Controller::Contextual,
            replace_recall: cfg.memory == MemoryMode::Hierarchical,
            scores: std::array::from_fn(|a| {
                (if cfg.controller == Controller::Contextual {
                    predictions[a] * 0.35
                } else {
                    0.0
                }) + if cfg.memory == MemoryMode::Hierarchical {
                    inputs[a][4] * 0.08
                } else {
                    0.0
                }
            }),
        })
    }
    pub fn acquire(
        &mut self,
        org: &Organism,
        inputs: [[f32; INPUTS]; 5],
        tick: u64,
        action: u8,
        reward: f32,
        cfg: &Config,
    ) {
        self.predictions = self.predict(&inputs);
        self.inputs = inputs;
        self.chosen_action = action;
        self.decision_tick = Some(tick);
        self.measured_reward = Some(reward);
        if cfg.controller == Controller::Contextual {
            let error = reward - self.predictions[usize::from(action)];
            self.squared_error_sum += f64::from(error).powi(2);
            self.prediction_count += 1;
            if cfg.plasticity {
                let a = usize::from(action);
                let norm = 1.0 + self.inputs[a].iter().map(|x| x * x).sum::<f32>();
                for i in 0..INPUTS {
                    self.weights[a][i] = (self.weights[a][i]
                        + org.genome.learning_rate
                            * 0.1
                            * error.clamp(-2.0, 2.0)
                            * self.inputs[a][i]
                            / norm)
                        .clamp(-2.0, 2.0);
                }
                self.learning_updates += 1;
            }
        }
        self.previous_reward = reward;
        if cfg.memory == MemoryMode::Hierarchical {
            for m in &org.memories {
                if !self.visible_keys.contains(&Key::of(m)) {
                    self.memory.observe(org.id, m.clone(), cfg.budget);
                }
            }
        }
        self.visible_keys = org.memories.iter().map(Key::of).collect();
    }
    fn validate(&self, org: &Organism, cfg: &Config, core: &Simulation) -> Result<()> {
        ensure!(
            self.owner == org.id
                && self.chosen_action < 5
                && self
                    .weights
                    .iter()
                    .flatten()
                    .all(|x| (-2.0..=2.0).contains(x))
                && self
                    .inputs
                    .iter()
                    .flatten()
                    .all(|x| x.is_finite() && (-1.0..=1.0).contains(x))
                && self.predictions.iter().all(|x| (-4.0..=4.0).contains(x))
                && self.previous_reward.is_finite()
                && self.squared_error_sum.is_finite()
                && self.squared_error_sum >= 0.0
                && self
                    .measured_reward
                    .is_none_or(|x| (-2.0..=2.0).contains(&x))
                && self.decision_tick.is_none_or(|t| t < core.tick)
                && self.learning_updates <= self.prediction_count,
            "invalid contextual controller state"
        );
        ensure!(
            self.visible_keys.len() <= core.config.memory_capacity
                && self
                    .visible_keys
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    == self.visible_keys.len(),
            "invalid acquisition keys"
        );
        self.memory.validate(
            org.id,
            cfg.budget,
            core.world.width,
            core.world.height,
            core.tick,
        )
    }
}
pub fn destination(x: u16, y: u16, action: u8, w: &World) -> (u16, u16) {
    match action {
        1 => (x, (y + w.height - 1) % w.height),
        2 => ((x + 1) % w.width, y),
        3 => (x, (y + 1) % w.height),
        4 => ((x + w.width - 1) % w.width, y),
        _ => (x, y),
    }
}
fn distance(a: &Organism, b: &Organism, w: &World) -> u32 {
    let dx = a.x.abs_diff(b.x);
    let dy = a.y.abs_diff(b.y);
    u32::from(dx.min(w.width - dx)) + u32::from(dy.min(w.height - dy))
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct History {
    pub tick: u64,
    pub available_food: f64,
    pub memories: usize,
    pub graph_edges: usize,
    pub births: u64,
    pub deaths: u64,
    pub contextual_updates: u64,
    pub prediction_mse: Option<f64>,
    pub mean_genome: [f64; 4],
    pub living: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lab {
    pub config: Config,
    pub core: Simulation,
    pub brains: BTreeMap<u64, Brain>,
    pub history: VecDeque<History>,
}
impl Lab {
    pub fn new(run: RunConfig, config: Config) -> Result<Self> {
        config.budget.validate()?;
        ensure!(
            run.memory_capacity == 32,
            "cognitive v1 uses the registered 32-record legacy trace ledger"
        );
        let core = Simulation::new(run, FACTORIAL_ARMS[1])?;
        let brains = core
            .population
            .iter()
            .map(|o| (o.id, Brain::new(o.id, core.config.seed)))
            .collect();
        let mut lab = Self {
            config,
            core,
            brains,
            history: VecDeque::new(),
        };
        lab.record();
        Ok(lab)
    }
    pub fn step(&mut self) {
        if self.core.tick >= crate::model::MAX_TICKS {
            return;
        }
        let tick = self.core.tick;
        let prepared: BTreeMap<_, _> = self
            .core
            .population
            .iter()
            .map(|o| {
                (
                    o.id,
                    (
                        self.brains[&o.id].sense(
                            o,
                            &self.core.world,
                            &self.core.population,
                            tick,
                            &self.config,
                        ),
                        o.food_collected,
                        o.threats_encountered,
                    ),
                )
            })
            .collect();
        let biases: BTreeMap<_, _> = prepared
            .iter()
            .filter_map(|(id, (input, _, _))| {
                self.brains[id].bias(input, &self.config).map(|b| (*id, b))
            })
            .collect();
        self.core.step_with_cognition(if biases.is_empty() {
            None
        } else {
            Some(&biases)
        });
        self.brains
            .retain(|id, _| self.core.population.iter().any(|o| o.id == *id));
        for org in &self.core.population {
            let brain = self
                .brains
                .entry(org.id)
                .or_insert_with(|| Brain::new(org.id, self.core.config.seed));
            if let Some((input, food, threats)) = prepared.get(&org.id) {
                let reward = -0.1 + (org.food_collected - food) as f32
                    - (org.threats_encountered - threats) as f32;
                brain.acquire(org, *input, tick, org.last_action, reward, &self.config);
            }
        }
        self.record();
    }
    fn record(&mut self) {
        let living = self.core.population.len();
        let mut mean = [0.0; 4];
        for o in &self.core.population {
            for (v, x) in mean.iter_mut().zip([
                o.genome.exploration,
                o.genome.risk_sensitivity,
                o.genome.sociality,
                o.genome.learning_rate,
            ]) {
                *v += f64::from(x);
            }
        }
        for v in &mut mean {
            *v /= living.max(1) as f64;
        }
        let count = self
            .brains
            .values()
            .map(|b| b.prediction_count)
            .sum::<u64>();
        self.history.push_back(History {
            tick: self.core.tick,
            available_food: self.core.world.food.iter().map(|f| f64::from(*f)).sum(),
            memories: self
                .brains
                .values()
                .map(|b| {
                    b.memory.episodes.len()
                        + b.memory
                            .patterns
                            .iter()
                            .map(|p| p.support.len())
                            .sum::<usize>()
                })
                .sum(),
            graph_edges: self.brains.values().map(|b| b.memory.edges.len()).sum(),
            births: self.core.stats.births,
            deaths: self.core.stats.deaths,
            contextual_updates: self.brains.values().map(|b| b.learning_updates).sum(),
            prediction_mse: if count == 0 {
                None
            } else {
                Some(
                    self.brains
                        .values()
                        .map(|b| b.squared_error_sum)
                        .sum::<f64>()
                        / count as f64,
                )
            },
            mean_genome: mean,
            living,
        });
        while self.history.len() > 512 {
            self.history.pop_front();
        }
    }
    pub fn validate(&self) -> Result<()> {
        self.core.validate()?;
        self.config.budget.validate()?;
        ensure!(
            self.core.config.memory_capacity == 32,
            "cognitive v1 requires its fixed trace ledger cap"
        );
        ensure!(
            self.core.treatment.code() == FACTORIAL_ARMS[1].code(),
            "this cognitive model requires its awake isolated acquisition treatment"
        );
        ensure!(
            self.brains.len() == self.core.population.len()
                && !self.history.is_empty()
                && self.history.len() <= 512,
            "invalid cognitive population/history"
        );
        for org in &self.core.population {
            self.brains
                .get(&org.id)
                .ok_or_else(|| anyhow::anyhow!("missing brain"))?
                .validate(org, &self.config, &self.core)?;
        }
        let mut previous = None;
        for p in &self.history {
            ensure!(
                p.tick <= self.core.tick
                    && previous.is_none_or(|t| t < p.tick)
                    && p.available_food.is_finite()
                    && p.available_food >= 0.0
                    && p.mean_genome
                        .iter()
                        .all(|x| x.is_finite() && (0.0..=1.0).contains(x))
                    && p.prediction_mse.is_none_or(|x| x.is_finite() && x >= 0.0),
                "invalid cognitive historical record"
            );
            previous = Some(p.tick);
        }
        ensure!(
            self.history
                .back()
                .is_some_and(|p| p.tick == self.core.tick),
            "stale cognitive history"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_control_is_byte_identical_and_contextual_state_is_deterministic_across_workers() {
        let cfg = RunConfig {
            population: 32,
            ..Default::default()
        };
        let mut old = Simulation::new(cfg.clone(), FACTORIAL_ARMS[1]).unwrap();
        let mut control = Lab::new(
            cfg.clone(),
            Config {
                memory: MemoryMode::Legacy,
                controller: Controller::Global,
                ..Default::default()
            },
        )
        .unwrap();
        for _ in 0..60 {
            old.step();
            control.step();
        }
        assert_eq!(
            serde_json::to_vec(&old).unwrap(),
            serde_json::to_vec(&control.core).unwrap()
        );
        let run = |threads| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(|| {
                    let mut l = Lab::new(
                        RunConfig {
                            population: 256,
                            ..cfg.clone()
                        },
                        Config::default(),
                    )
                    .unwrap();
                    for _ in 0..40 {
                        l.step();
                    }
                    l.validate().unwrap();
                    serde_json::to_vec(&l).unwrap()
                })
        };
        assert_eq!(run(1), run(4));
    }
    #[test]
    fn contextual_reward_updates_are_local_bounded_and_frozen_control_is_inert() {
        let sim = Simulation::new(RunConfig::default(), FACTORIAL_ARMS[1]).unwrap();
        let o = &sim.population[0];
        let mut b = Brain::new(o.id, 44);
        b.weights = [[0.0; INPUTS]; 5];
        let mut x = [[0.0; INPUTS]; 5];
        x[2][0] = 1.0;
        x[2][1] = 1.0;
        let before = b.weights;
        let frozen = Config {
            plasticity: false,
            ..Default::default()
        };
        b.acquire(o, x, 0, 2, 1.0, &frozen);
        assert_eq!(before, b.weights);
        for _ in 0..100 {
            b.acquire(o, x, 0, 2, 1.0, &Config::default());
        }
        assert!(b.predict(&x)[2] > 0.2);
        assert_eq!(b.weights[1], before[1]);
        assert!(b.weights.iter().flatten().all(|w| (-2.0..=2.0).contains(w)));
    }
}

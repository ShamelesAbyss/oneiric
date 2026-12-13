//! Executable, local dream habitats. These are synthetic rollouts, not waking observations.
use crate::{
    model::{Cue, Organism, RunConfig, WakingObservation},
    rng::{DetRng, keyed_seed},
    world::World,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const SIDE: usize = 7;
const TILES: usize = SIDE * SIDE;
const CENTER: usize = TILES / 2;
const MAX_ANCHORS: usize = 8;
pub const HORIZON: usize = 8;
pub const RETAINED_SCENES: usize = 256;
pub const WORST_RETAINED_BYTES: u128 = 16 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DreamMode {
    #[default]
    Replay,
    /// Same sampled anchors, actions and execution horizon; no deliberate distortion.
    Neutral,
    /// Shift resource patches, introduce a barrier, or recombine observations.
    Counterfactual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Distortion {
    None,
    ResourceDrift,
    HazardFront,
    Mosaic,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    pub memory_id: u64,
    pub source_id: u64,
    pub original_tick: u64,
    pub observation: WakingObservation,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile {
    pub food: f32,
    pub hazard: f32,
    /// Absent for procedural filler. Present refers to a sourced observation,
    /// not a claim that transformed tile values were observed while awake.
    pub food_source: Option<Provenance>,
    pub hazard_source: Option<Provenance>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    pub action: u8,
    pub x: u8,
    pub y: u8,
    pub food_harvested: f32,
    pub hazard_cost: f32,
    pub balance: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rollout {
    pub transitions: Vec<Transition>,
    pub utility: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub seed: u64,
    pub tick: u64,
    pub organism_id: u64,
    pub distortion: Distortion,
    pub anchor: Provenance,
    pub initial_tiles: Vec<Tile>,
    pub familiar: Rollout,
    pub alternative: Rollout,
    pub applied_delta: f32,
}

fn bounded_offset(origin: u16, target: u16, span: u16) -> Option<i32> {
    let span = i32::from(span);
    let delta = (i32::from(target) - i32::from(origin) + span / 2).rem_euclid(span) - span / 2;
    (delta.abs() <= SIDE as i32 / 2).then_some(delta)
}

pub(crate) fn scene_tiles(
    anchors: &[Provenance],
    cfg: &RunConfig,
    seed: u64,
    distortion: Distortion,
) -> [Tile; TILES] {
    let mut rng = DetRng::new(seed);
    let mut tiles = std::array::from_fn(|_| Tile {
        food: 0.03 + rng.unit_f32() * 0.20,
        hazard: 0.01 + rng.unit_f32() * 0.06,
        food_source: None,
        hazard_source: None,
    });
    let anchor = anchors[0].observation;
    // Older overlapping observations never overwrite fresher observations.
    for (index, source) in anchors.iter().enumerate().rev() {
        let obs = source.observation;
        let tile = if index == 0 {
            CENTER
        } else if distortion == Distortion::Mosaic {
            let hash = keyed_seed(seed, source.original_tick, source.memory_id, 0x4D4F_5341);
            let mut candidate = (hash % TILES as u64) as usize;
            // Stitch different fragments into unused non-anchor cells; do not
            // silently drop observations on a collision.
            while candidate == CENTER || tiles[candidate].food_source.is_some() {
                candidate = (candidate + 1) % TILES;
            }
            candidate
        } else if let (Some(dx), Some(dy)) = (
            bounded_offset(anchor.x, obs.x, cfg.world_width),
            bounded_offset(anchor.y, obs.y, cfg.world_height),
        ) {
            (CENTER as i32 + dy * SIDE as i32 + dx) as usize
        } else {
            continue;
        };
        tiles[tile] = Tile {
            food: obs.food,
            hazard: obs.hazard,
            food_source: Some(*source),
            hazard_source: Some(*source),
        };
    }
    match distortion {
        Distortion::None | Distortion::Mosaic => {}
        Distortion::ResourceDrift => {
            let original = tiles;
            for (i, tile) in tiles.iter_mut().enumerate() {
                let source = original[(i / SIDE) * SIDE + (i % SIDE + SIDE - 2) % SIDE];
                // Resource provenance follows the food; hazard provenance stays put.
                tile.food = source.food;
                tile.food_source = source.food_source;
            }
        }
        Distortion::HazardFront => {
            let column = 2 + (seed % 3) as usize;
            for row in 0..SIDE {
                let cell = &mut tiles[row * SIDE + column];
                cell.hazard = (cell.hazard + 0.40).min(1.0);
                cell.food *= 0.55;
            }
        }
    }
    tiles
}

pub(crate) fn destination(position: usize, action: u8) -> usize {
    let x = position % SIDE;
    let y = position / SIDE;
    match action {
        1 if y > 0 => position - SIDE,
        2 if x + 1 < SIDE => position + 1,
        3 if y + 1 < SIDE => position + SIDE,
        4 if x > 0 => position - 1,
        _ => position,
    }
}

fn rollout(tiles: [Tile; TILES], org: &Organism, initial: u8, seed: u64) -> Rollout {
    rollout_n(tiles, org, initial, seed, HORIZON)
}

pub(crate) fn rollout_n(
    mut tiles: [Tile; TILES],
    org: &Organism,
    initial: u8,
    seed: u64,
    horizon: usize,
) -> Rollout {
    let mut position = CENTER;
    let mut balance = 0.0;
    let mut transitions = Vec::with_capacity(horizon);
    // Fixed-horizon execution both arms; no hidden compute savings from early stopping.
    for tick in 0..horizon {
        let action = if tick == 0 {
            initial
        } else {
            (0..5)
                .max_by(|a, b| {
                    let score = |action: u8| {
                        let next = destination(position, action);
                        let tile = tiles[next];
                        let mut rng =
                            DetRng::new(keyed_seed(seed, tick as u64, next as u64, action as u64));
                        tile.food.min(0.20) * 3.0
                            - tile.hazard * (1.4 + org.genome.risk_sensitivity)
                            + org.q_values[action as usize] * 0.08
                            - if action != 0 && position == next {
                                0.25
                            } else {
                                0.0
                            }
                            + rng.unit_f32() * 0.04
                    };
                    score(*a).total_cmp(&score(*b)).then_with(|| b.cmp(a))
                })
                .unwrap_or(0)
        };
        position = destination(position, action);
        let tile = &mut tiles[position];
        let food_harvested = tile.food.min(0.12);
        tile.food -= food_harvested;
        let hazard_cost = tile.hazard * 0.85;
        balance += food_harvested * 3.0 - hazard_cost - 0.10 - if action == 0 { 0.0 } else { 0.02 };
        transitions.push(Transition {
            action,
            x: (position % SIDE) as u8,
            y: (position / SIDE) as u8,
            food_harvested,
            hazard_cost,
            balance,
        });
    }
    Rollout {
        transitions,
        utility: balance,
    }
}

pub(crate) fn execute(
    org: &mut Organism,
    world: &World,
    tick: u64,
    config: &RunConfig,
    learn: bool,
) -> Option<Scene> {
    if config.dream_mode == DreamMode::Replay {
        return None;
    }
    // Require this organism's own sensor observation for the anchor. Other
    // retained traces may be transferred; they always carry their source ID.
    let home = org
        .memories
        .iter()
        .rev()
        .find(|m| m.source_id == org.id && m.observation.is_some())?;
    let obs = home.observation?;
    let mut anchors = Vec::with_capacity(MAX_ANCHORS);
    anchors.push(Provenance {
        memory_id: home.id,
        source_id: home.source_id,
        original_tick: home.created_tick,
        observation: obs,
    });
    for m in org.memories.iter().rev() {
        if anchors.len() == MAX_ANCHORS {
            break;
        }
        if let Some(observation) = m.observation
            && !anchors
                .iter()
                .any(|a| a.observation.x == observation.x && a.observation.y == observation.y)
        {
            anchors.push(Provenance {
                memory_id: m.id,
                source_id: m.source_id,
                original_tick: m.created_tick,
                observation,
            });
        }
    }
    let seed = keyed_seed(config.seed, tick, org.id, 0x4D4F_5250_4845_5553);
    let distortion = match config.dream_mode {
        DreamMode::Counterfactual => match seed % 3 {
            0 => Distortion::ResourceDrift,
            1 => Distortion::HazardFront,
            _ => Distortion::Mosaic,
        },
        _ => Distortion::None,
    };
    let tiles = scene_tiles(&anchors, config, seed, distortion);
    let familiar_action = home.action;
    let alternative_action = (familiar_action + 1 + ((seed >> 8) % 4) as u8) % 5;
    let familiar = rollout(tiles, org, familiar_action, seed);
    let alternative = rollout(tiles, org, alternative_action, seed);
    let difference = alternative.utility - familiar.utility;
    // Only consolidate an advantage consistent with the organism's waking context:
    // e.g., do not encourage rerouting towards a tile currently recognized as hazardous.
    let (dx, dy) = [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)][alternative_action as usize];
    let x = (i32::from(org.x) + dx).rem_euclid(i32::from(world.width)) as u16;
    let y = (i32::from(org.y) + dy).rem_euclid(i32::from(world.height)) as u16;
    let safe = world.hazard_at(x, y) <= 0.12;
    let anchor_relevant = home.cue != Cue::Threat || world.hazard_at(org.x, org.y) > 0.08;
    let delta = if learn && difference > 0.07 && safe && anchor_relevant {
        (difference.min(0.5) * org.genome.learning_rate * 0.20).min(0.04)
    } else {
        0.0
    };
    let mut applied_delta = 0.0;
    if delta > 0.0 {
        let q = &mut org.q_values[alternative_action as usize];
        let previous = *q;
        *q = (*q + delta).clamp(-4.0, 4.0);
        applied_delta = *q - previous;
    }
    Some(Scene {
        seed,
        tick,
        organism_id: org.id,
        distortion,
        anchor: anchors[0],
        initial_tiles: tiles.to_vec(),
        familiar,
        alternative,
        applied_delta,
    })
}

pub(crate) fn retain_recent(history: &mut VecDeque<Scene>, scene: Scene) {
    if history.len() == RETAINED_SCENES {
        history.pop_front();
    }
    history.push_back(scene);
}

impl Scene {
    pub(crate) fn valid(&self, cfg: &RunConfig, now: u64) -> bool {
        self.tick <= now
            && self.initial_tiles.len() == TILES
            && self.anchor.source_id == self.organism_id
            && self.anchor.original_tick <= self.tick
            && self.anchor.observation.valid(cfg)
            && self.initial_tiles.iter().all(|t| {
                (0.0..=1.0).contains(&t.food)
                    && (0.0..=1.0).contains(&t.hazard)
                    && [t.food_source, t.hazard_source]
                        .iter()
                        .flatten()
                        .all(|p| p.original_tick <= self.tick && p.observation.valid(cfg))
            })
            && [&self.familiar, &self.alternative].iter().all(|r| {
                r.transitions.len() == HORIZON
                    && r.utility.is_finite()
                    && r.transitions.iter().all(|t| {
                        usize::from(t.x) < SIDE
                            && usize::from(t.y) < SIDE
                            && t.action < 5
                            && t.food_harvested.is_finite()
                            && t.hazard_cost.is_finite()
                            && t.balance.is_finite()
                    })
            })
            && (0.0..=0.04001).contains(&self.applied_delta)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::{FACTORIAL_ARMS, Memory},
        sim::Simulation,
    };

    fn context(seed: u64, captured_tick: u64, mode: DreamMode) -> Simulation {
        let config = RunConfig {
            seed,
            dream_mode: mode,
            population: 1,
            ..Default::default()
        };
        let mut sim = Simulation::new(config, FACTORIAL_ARMS[7]).unwrap();
        sim.population[0].memories.push_back(Memory {
            id: 90,
            cue: Cue::Resource,
            action: 2,
            valence: 1.0,
            salience: 1.0,
            created_tick: captured_tick,
            source_id: 0,
            symbol: 10,
            observation: Some(WakingObservation {
                x: 0,
                y: 0,
                food: 0.98,
                hazard: 0.05,
            }),
        });
        sim.population[0].memories.push_back(Memory {
            id: 91,
            cue: Cue::Threat,
            action: 1,
            valence: -1.0,
            salience: 1.0,
            created_tick: captured_tick,
            source_id: 500,
            symbol: 17,
            observation: Some(WakingObservation {
                x: 47,
                y: 0,
                food: 0.10,
                hazard: 0.19,
            }),
        });
        sim
    }

    #[test]
    fn neutral_matches_horizon_and_actions_but_does_not_apply_world_distortion() {
        let tick = 24;
        let seed = (1..)
            .find(|&n| keyed_seed(n, tick, 0, 0x4D4F_5250_4845_5553).is_multiple_of(3))
            .unwrap();
        let mut sim = context(seed, 12, DreamMode::Neutral);
        let untouched_food = sim.world.food.clone();
        let waking_values = sim.population[0].q_values;
        let neutral =
            execute(&mut sim.population[0], &sim.world, tick, &sim.config, false).unwrap();
        assert_eq!(neutral.distortion, Distortion::None);
        assert_eq!(
            neutral.initial_tiles[CENTER].food_source,
            Some(neutral.anchor)
        );
        assert_eq!(
            neutral.initial_tiles[CENTER - 1]
                .hazard_source
                .unwrap()
                .memory_id,
            91
        );
        sim.config.dream_mode = DreamMode::Counterfactual;
        let shifted =
            execute(&mut sim.population[0], &sim.world, tick, &sim.config, false).unwrap();
        assert_eq!(shifted.distortion, Distortion::ResourceDrift);
        assert_eq!(shifted.anchor, neutral.anchor);
        assert_eq!(
            shifted.initial_tiles[CENTER + 2].food_source,
            Some(neutral.anchor)
        );
        assert_eq!(
            shifted.initial_tiles[CENTER].hazard_source,
            Some(neutral.anchor)
        );
        assert_eq!(
            shifted.familiar.transitions[0].action,
            neutral.familiar.transitions[0].action
        );
        assert_eq!(
            shifted.alternative.transitions[0].action,
            neutral.alternative.transitions[0].action
        );
        assert_ne!(
            shifted.alternative.transitions,
            neutral.alternative.transitions
        );
        assert!(shifted.valid(&sim.config, tick));
        assert_eq!(
            shifted,
            execute(&mut sim.population[0], &sim.world, tick, &sim.config, false).unwrap()
        );
        assert_eq!(sim.world.food, untouched_food);
        assert_eq!(sim.population[0].q_values, waking_values);
    }

    #[test]
    fn rollout_depletes_its_own_supply_and_never_borrows_another_branches_state() {
        let mut sim = context(1, 0, DreamMode::Neutral);
        sim.population[0].q_values = [4.0, -4.0, -4.0, -4.0, -4.0];
        let mut tiles = [Tile {
            food: 0.0,
            hazard: 0.0,
            food_source: None,
            hazard_source: None,
        }; TILES];
        tiles[CENTER].food = 0.17;
        let a = rollout(tiles, &sim.population[0], 0, 1);
        let b = rollout(tiles, &sim.population[0], 0, 1);
        assert_eq!(a, b);
        assert_eq!(a.transitions.len(), HORIZON);
        assert!((a.transitions.iter().map(|t| t.food_harvested).sum::<f32>() - 0.17).abs() < 1e-6);
        assert!(
            a.transitions
                .iter()
                .skip(2)
                .all(|t| t.food_harvested == 0.0)
        );
    }

    #[test]
    fn actual_waking_records_drive_scenes_and_persist_with_bounded_consolidation() {
        use crate::persistence::{load_checkpoint, save_checkpoint};
        let cfg = RunConfig {
            seed: 44_041,
            population: 12,
            dream_interval: 4,
            dream_mode: DreamMode::Counterfactual,
            ..Default::default()
        };
        let mut sim = Simulation::new(cfg, FACTORIAL_ARMS[7]).unwrap();
        for _ in 0..120 {
            sim.step();
        }
        assert!(sim.stats.executable_scenes > RETAINED_SCENES as u64);
        assert_eq!(
            sim.stats.executable_steps,
            sim.stats.executable_scenes * (HORIZON * 2) as u64
        );
        assert_eq!(sim.executable_dream_history.len(), RETAINED_SCENES);
        assert_eq!(sim.stats.dream_nodes, 0);
        assert!(sim.stats.scene_consolidations > 0);
        assert!(
            sim.executable_dream_history
                .iter()
                .all(|s| s.anchor.original_tick < s.tick)
        );
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("morpheus.json");
        save_checkpoint(&p, &sim).unwrap();
        let mut resumed = load_checkpoint(p).unwrap();
        assert_eq!(
            sim.executable_dream_history,
            resumed.executable_dream_history
        );
        sim.step();
        resumed.step();
        assert_eq!(
            serde_json::to_vec(&sim).unwrap(),
            serde_json::to_vec(&resumed).unwrap()
        );
    }
}

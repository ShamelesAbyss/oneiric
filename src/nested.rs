//! Budgeted nested local habitats, with a matched flat continuation control.
use crate::{
    counterfactual::{self, Rollout, SIDE, Scene, Tile},
    model::{Organism, RunConfig},
    rng::{DetRng, keyed_seed},
    world::World,
};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

const CELLS: usize = SIDE * SIDE;
pub const CHILD_HORIZON: usize = 4;
const CHILD_COST: usize = 2 * CHILD_HORIZON;
pub const MAX_BUDGET: u8 = 64;
pub(crate) const HISTORY_LIMIT: usize = 64;
pub(crate) const RETAINED_BYTES: u128 = 96 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NestMode {
    #[default]
    Off,
    FlatControl,
    Recursive,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    pub index: u8,
    /// None means this continuation starts from the base Morpheus scene.
    pub parent: Option<u8>,
    pub depth: u8,
    pub source_x: u8,
    pub source_y: u8,
    pub initial_tiles: Vec<Tile>,
    pub reference: Rollout,
    pub alternate: Rollout,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trial {
    pub origin_seed: u64,
    pub tick: u64,
    pub organism_id: u64,
    pub mode: NestMode,
    pub layers: Vec<Layer>,
    pub budget: u8,
    pub decisions: u8,
    pub nominated_action: Option<u8>,
    pub mean_advantage: f32,
    pub applied_delta: f32,
}

#[derive(Clone, Copy)]
struct Snapshot {
    tiles: [Tile; CELLS],
    x: u8,
    y: u8,
}

fn after_path(tiles: [Tile; CELLS], path: &Rollout) -> Snapshot {
    let mut depleted = tiles;
    let mut x = (SIDE / 2) as u8;
    let mut y = (SIDE / 2) as u8;
    for m in &path.transitions {
        x = m.x;
        y = m.y;
        let tile = &mut depleted[usize::from(y) * SIDE + usize::from(x)];
        tile.food = (tile.food - m.food_harvested).max(0.0);
    }
    Snapshot {
        tiles: depleted,
        x,
        y,
    }
}

fn reframe(parent: Snapshot, seed: u64) -> [Tile; CELLS] {
    // Move the observed terminal location to the center. Copy input into a
    // new field and apply a deterministic perturbation, never a shared reference.
    std::array::from_fn(|i| {
        let old_x = (i % SIDE + usize::from(parent.x) + SIDE - SIDE / 2) % SIDE;
        let old_y = (i / SIDE + usize::from(parent.y) + SIDE - SIDE / 2) % SIDE;
        let mut tile = parent.tiles[old_y * SIDE + old_x];
        let mut rng = DetRng::new(keyed_seed(seed, 0, i as u64, 0x0046_4F4C_4445_4421));
        tile.hazard = (tile.hazard + (rng.unit_f32() - 0.5) * 0.14).clamp(0.0, 1.0);
        tile
    })
}

fn best<'a>(a: &'a Rollout, b: &'a Rollout) -> &'a Rollout {
    if b.utility > a.utility { b } else { a }
}

pub fn layer_count(budget: u8, limit: u8) -> usize {
    usize::from(budget.min(MAX_BUDGET))
        .div_euclid(CHILD_COST)
        .min(usize::from(limit))
}

pub(crate) fn execute(
    root: &Scene,
    org: &mut Organism,
    config: &RunConfig,
    waking: &World,
    learn: bool,
) -> Option<Trial> {
    if config.nest_mode == NestMode::Off {
        return None;
    }
    let count = layer_count(config.nest_budget, config.nest_depth);
    if count == 0 {
        return None;
    }
    let root_tiles: [Tile; CELLS] = root.initial_tiles.as_slice().try_into().ok()?;
    let root_path = best(&root.familiar, &root.alternative);
    let base = after_path(root_tiles, root_path);
    let mut current = base;
    let mut layers = Vec::with_capacity(count);
    let mut scores = [0.0_f32; 5];
    let mut support = [0_u8; 5];
    for index in 0..count {
        let recursive = config.nest_mode == NestMode::Recursive;
        let source = if recursive { current } else { base };
        let seed = keyed_seed(root.seed, root.tick, org.id, 0x4F55_524F ^ index as u64);
        let tiles = reframe(source, seed);
        // Both modes nominate identical initial actions and perturbation streams
        // for the same root/slot. The inherited field is the only input contrast.
        let reference_action = root_path.transitions[0].action;
        let alternative = (reference_action + 1 + ((seed >> 8) % 4) as u8) % 5;
        let a = counterfactual::rollout_n(tiles, org, reference_action, seed, CHILD_HORIZON);
        let b = counterfactual::rollout_n(tiles, org, alternative, seed, CHILD_HORIZON);
        let selected = best(&a, &b);
        if recursive {
            current = after_path(tiles, selected);
        }
        let d = b.utility - a.utility;
        support[alternative as usize] += 1;
        scores[alternative as usize] += d;
        layers.push(Layer {
            index: index as u8,
            parent: if recursive && index > 0 {
                Some((index - 1) as u8)
            } else {
                None
            },
            depth: if recursive { (index + 1) as u8 } else { 1 },
            source_x: source.x,
            source_y: source.y,
            initial_tiles: tiles.to_vec(),
            reference: a,
            alternate: b,
        });
    }
    let nomination = scores
        .into_iter()
        .zip(support)
        .enumerate()
        .filter(|(_, (_, n))| *n > 0)
        .map(|(i, (s, n))| (i as u8, s / f32::from(n)))
        .filter(|(_, delta)| *delta > 0.10)
        .max_by(|a, b| a.1.total_cmp(&b.1).then_with(|| b.0.cmp(&a.0)));
    let mut applied_delta = 0.0;
    if let Some((action, advantage)) = nomination
        && learn
    {
        let (dx, dy) = [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)][action as usize];
        let x = (i32::from(org.x) + dx).rem_euclid(i32::from(waking.width)) as u16;
        let y = (i32::from(org.y) + dy).rem_euclid(i32::from(waking.height)) as u16;
        if waking.hazard_at(x, y) <= 0.12 {
            let q = &mut org.q_values[action as usize];
            let previous = *q;
            *q = (*q + (advantage.min(0.5) * org.genome.learning_rate * 0.12).min(0.025))
                .clamp(-4.0, 4.0);
            applied_delta = *q - previous;
        }
    }
    Some(Trial {
        origin_seed: root.seed,
        tick: root.tick,
        organism_id: org.id,
        mode: config.nest_mode,
        layers,
        budget: config.nest_budget,
        decisions: (count * CHILD_COST) as u8,
        nominated_action: nomination.map(|(a, _)| a),
        mean_advantage: nomination.map_or(0.0, |(_, d)| d),
        applied_delta,
    })
}

pub(crate) fn record(history: &mut VecDeque<Trial>, trial: Trial) {
    if history.len() == HISTORY_LIMIT {
        history.pop_front();
    }
    history.push_back(trial);
}

impl Trial {
    pub(crate) fn valid(&self, config: &RunConfig, tick: u64) -> bool {
        let n = layer_count(self.budget, config.nest_depth);
        self.tick <= tick
            && self.mode == config.nest_mode
            && self.mode != NestMode::Off
            && self.budget == config.nest_budget
            && self.budget <= MAX_BUDGET
            && n > 0
            && n == self.layers.len()
            && self.decisions as usize == n * CHILD_COST
            && self.decisions <= self.budget
            && self.nominated_action.is_none_or(|a| a < 5)
            && self.mean_advantage.is_finite()
            && (0.0..=0.02501).contains(&self.applied_delta)
            && self.layers.iter().enumerate().all(|(i, l)| {
                let expected = if self.mode == NestMode::Recursive && i > 0 {
                    Some((i - 1) as u8)
                } else {
                    None
                };
                let depth = if self.mode == NestMode::Recursive {
                    i + 1
                } else {
                    1
                };
                l.index as usize == i
                    && l.parent == expected
                    && usize::from(l.depth) == depth
                    && usize::from(l.source_x) < SIDE
                    && usize::from(l.source_y) < SIDE
                    && l.initial_tiles.len() == CELLS
                    && l.initial_tiles.iter().all(|tile| {
                        (0.0..=1.0).contains(&tile.food)
                            && (0.0..=1.0).contains(&tile.hazard)
                            && [tile.food_source, tile.hazard_source]
                                .iter()
                                .flatten()
                                .all(|p| {
                                    p.original_tick <= self.tick && p.observation.valid(config)
                                })
                    })
                    && [&l.reference, &l.alternate]
                        .iter()
                        .all(|r| valid_rollout(r, &l.initial_tiles))
            })
            && self.layers.windows(2).all(|p| {
                if self.mode == NestMode::Recursive {
                    let prior = best(&p[0].reference, &p[0].alternate);
                    let primary =
                        after_path(p[0].initial_tiles.as_slice().try_into().unwrap(), prior);
                    let seed = keyed_seed(
                        self.origin_seed,
                        self.tick,
                        self.organism_id,
                        0x4F55_524F ^ u64::from(p[1].index),
                    );
                    (p[1].source_x, p[1].source_y) == (primary.x, primary.y)
                        && p[1].initial_tiles.as_slice() == reframe(primary, seed)
                } else {
                    (p[1].source_x, p[1].source_y) == (p[0].source_x, p[0].source_y)
                        && p[1]
                            .initial_tiles
                            .iter()
                            .zip(&p[0].initial_tiles)
                            .all(|(a, b)| {
                                a.food == b.food
                                    && a.food_source == b.food_source
                                    && a.hazard_source == b.hazard_source
                            })
                }
            })
    }
}

fn valid_rollout(r: &Rollout, tiles: &[Tile]) -> bool {
    if r.transitions.len() != CHILD_HORIZON || !r.utility.is_finite() {
        return false;
    }
    let mut pos = (SIDE * SIDE) / 2;
    let mut amount: [f32; CELLS] = std::array::from_fn(|i| tiles[i].food);
    let mut balance = 0.0;
    for transition in &r.transitions {
        if transition.action >= 5 {
            return false;
        }
        pos = counterfactual::destination(pos, transition.action);
        if transition.x as usize != pos % SIDE || transition.y as usize != pos / SIDE {
            return false;
        }
        let harvested = amount[pos].min(0.12);
        let hazard = tiles[pos].hazard * 0.85;
        amount[pos] -= harvested;
        balance +=
            harvested * 3.0 - hazard - 0.10 - if transition.action == 0 { 0.0 } else { 0.02 };
        if transition.food_harvested != harvested
            || transition.hazard_cost != hazard
            || transition.balance != balance
        {
            return false;
        }
    }
    r.utility == balance
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{counterfactual::DreamMode, model::FACTORIAL_ARMS, sim::Simulation};

    #[test]
    fn checked_budget_shared_by_every_child_and_its_two_paths() {
        for budget in 0..=MAX_BUDGET {
            for cap in 1..=16 {
                let layers = layer_count(budget, cap);
                assert!(layers * CHILD_COST <= usize::from(budget));
                assert!(layers <= usize::from(cap));
                assert!(
                    layers == usize::from(cap) || (layers + 1) * CHILD_COST > usize::from(budget)
                );
            }
        }
    }

    #[test]
    fn paired_trials_match_cost_and_first_layer_but_deeper_rooms_inherit_change() {
        let config = RunConfig {
            population: 18,
            dream_interval: 4,
            dream_mode: DreamMode::Counterfactual,
            nest_mode: NestMode::Recursive,
            nest_budget: 31,
            ..Default::default()
        };
        let mut recursive = Simulation::new(config.clone(), FACTORIAL_ARMS[6]).unwrap();
        let mut flat = Simulation::new(
            RunConfig {
                nest_mode: NestMode::FlatControl,
                ..config
            },
            FACTORIAL_ARMS[6],
        )
        .unwrap();
        for _ in 0..36 {
            recursive.step();
            flat.step();
        }
        assert!(!recursive.nested_history.is_empty());
        assert_eq!(recursive.stats.nested_trials, flat.stats.nested_trials);
        assert_eq!(
            recursive.stats.nested_decisions,
            flat.stats.nested_decisions
        );
        assert_eq!(recursive.world.food, flat.world.food);
        assert_eq!(
            serde_json::to_vec(&recursive.population).unwrap(),
            serde_json::to_vec(&flat.population).unwrap()
        );
        let mut witnessed_changed_food = false;
        for (r, f) in recursive.nested_history.iter().zip(&flat.nested_history) {
            assert_eq!(r.origin_seed, f.origin_seed);
            assert_eq!(r.layers[0], f.layers[0]);
            assert_eq!(r.decisions, 24);
            assert_eq!(r.layers[2].parent, Some(1));
            assert_eq!(f.layers[2].parent, None);
            witnessed_changed_food |= r.layers[2]
                .initial_tiles
                .iter()
                .zip(&f.layers[2].initial_tiles)
                .any(|(x, y)| x.food != y.food);
        }
        assert!(witnessed_changed_food);
        recursive.validate().unwrap();
        flat.validate().unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ouroboros.json");
        crate::persistence::save_checkpoint(&path, &recursive).unwrap();
        let mut resumed = crate::persistence::load_checkpoint(path).unwrap();
        recursive.step();
        resumed.step();
        assert_eq!(
            serde_json::to_vec(&recursive).unwrap(),
            serde_json::to_vec(&resumed).unwrap()
        );
    }
}

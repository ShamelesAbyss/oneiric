//! Simultaneous-action synthetic habitats for individually controlled participants.
use crate::{
    counterfactual::{self, Distortion, HORIZON, Provenance, SIDE, Tile},
    memory,
    model::{Memory, Organism, RunConfig, SharedDreamSession},
    rng::{DetRng, keyed_seed},
    world::World,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

const TILE_COUNT: usize = SIDE * SIDE;
const CENTER: usize = TILE_COUNT / 2;
const RESOURCE_SCALE: u16 = 10_000;
const HARVEST: u16 = 1_200;
const MAX_PARTICIPANTS: usize = 4;
pub(crate) const HISTORY_LIMIT: usize = 192;
pub(crate) const RETAINED_BYTES: u128 = 24 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SharedMode {
    #[default]
    Replay,
    SharedHabitat,
    IsolatedRooms,
    PartitionedRooms,
    ExchangeControl,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Move {
    pub action: u8,
    pub destination: u8,
    pub harvest: u16,
    pub hazard_cost: f32,
    pub utility: f32,
    pub neighbors: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Participant {
    pub id: u64,
    pub start: u8,
    pub moves: Vec<Move>,
    pub applied_delta: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transfer {
    pub donor: u64,
    pub receiver: u64,
    pub memory_id: u64,
    pub original_source: u64,
    pub original_tick: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Scene {
    pub id: u64,
    pub tick: u64,
    pub mode: SharedMode,
    pub anchor: Provenance,
    pub tiles: Vec<Tile>,
    pub participants: Vec<Participant>,
    pub direct_transfers: Vec<Transfer>,
    pub contested_cells: u16,
    pub starting_food: u32,
    pub remaining_food: u32,
}

#[derive(Clone, Copy)]
struct Agent {
    id: u64,
    start: usize,
    risk: f32,
    crowd_aversion: f32,
    preference: [f32; 5],
}

fn split(food: u16, n: usize, offset: usize) -> ([u16; MAX_PARTICIPANTS], u16) {
    let claim = food.min(HARVEST * n as u16);
    let base = claim / n as u16;
    let remainder = claim % n as u16;
    let mut grants = [0; MAX_PARTICIPANTS];
    for (i, grant) in grants.iter_mut().take(n).enumerate() {
        *grant = base + u16::from(((i + n - offset) % n) < usize::from(remainder));
    }
    (grants, claim)
}

fn initial_food_rooms(
    id: u64,
    mode: SharedMode,
    tiles: &[Tile],
    n: usize,
) -> ([[u16; TILE_COUNT]; MAX_PARTICIPANTS], usize) {
    let room_count = if mode == SharedMode::SharedHabitat {
        1
    } else {
        n
    };
    let initial: [u16; TILE_COUNT] =
        std::array::from_fn(|i| (tiles[i].food * f32::from(RESOURCE_SCALE)).round() as u16);
    let mut rooms = [initial; MAX_PARTICIPANTS];
    let partitioned = matches!(
        mode,
        SharedMode::PartitionedRooms | SharedMode::ExchangeControl
    );
    if partitioned {
        for (tile, &amount) in initial.iter().enumerate() {
            let remainder_start =
                (keyed_seed(id, 0, tile as u64, 0x0051_554F_5441) % n as u64) as usize;
            let base = amount / n as u16;
            let remainder = usize::from(amount % n as u16);
            for (i, room) in rooms[..n].iter_mut().enumerate() {
                room[tile] = base + u16::from((i + n - remainder_start) % n < remainder);
            }
        }
    }
    (rooms, room_count)
}

fn run(
    id: u64,
    tick: u64,
    mode: SharedMode,
    anchor: Provenance,
    tiles: [Tile; TILE_COUNT],
    mut members: Vec<Agent>,
) -> Scene {
    members.sort_by_key(|a| a.id);
    let n = members.len();
    let shared = mode == SharedMode::SharedHabitat;
    let (mut rooms, room_count) = initial_food_rooms(id, mode, &tiles, n);
    let starting_food = rooms[..room_count]
        .iter()
        .flatten()
        .map(|&v| u32::from(v))
        .sum();
    let mut positions: [usize; MAX_PARTICIPANTS] =
        std::array::from_fn(|i| members.get(i).map_or(CENTER, |m| m.start));
    let mut totals = [0.0; MAX_PARTICIPANTS];
    let mut participants: Vec<_> = members
        .iter()
        .map(|m| Participant {
            id: m.id,
            start: m.start as u8,
            moves: Vec::with_capacity(HORIZON),
            applied_delta: 0.0,
        })
        .collect();
    let mut contested_cells = 0;
    for step in 0..HORIZON {
        let mut destinations = [CENTER; MAX_PARTICIPANTS];
        let mut actions = [0; MAX_PARTICIPANTS];
        let mut occupants = [0_u8; TILE_COUNT];
        if shared {
            for &position in &positions[..n] {
                occupants[position] += 1;
            }
        }
        // All controllers observe before any actor moves or spends resources.
        for (i, member) in members.iter().enumerate() {
            let room = if shared { 0 } else { i };
            let mut best = f32::NEG_INFINITY;
            for action in 0..5 {
                let next = counterfactual::destination(positions[i], action);
                let mut rng =
                    DetRng::new(keyed_seed(id, step as u64, member.id, u64::from(action)));
                let neighbors =
                    occupants[next].saturating_sub(u8::from(shared && next == positions[i]));
                let score = f32::from(rooms[room][next].min(HARVEST)) / f32::from(RESOURCE_SCALE)
                    * 4.0
                    - tiles[next].hazard * (1.4 + member.risk)
                    + member.preference[action as usize] * 0.06
                    - f32::from(neighbors) * member.crowd_aversion
                    - if action != 0 && next == positions[i] {
                        0.25
                    } else {
                        0.0
                    }
                    + rng.unit_f32() * 0.055;
                if score > best {
                    best = score;
                    actions[i] = action;
                    destinations[i] = next;
                }
            }
        }
        let mut claims = [0; MAX_PARTICIPANTS];
        let mut neighbors = [0; MAX_PARTICIPANTS];
        if shared {
            let mut handled = [false; TILE_COUNT];
            for &tile in &destinations[..n] {
                if handled[tile] {
                    continue;
                }
                handled[tile] = true;
                let mut indices = [0; MAX_PARTICIPANTS];
                let mut count = 0;
                for (i, &target) in destinations[..n].iter().enumerate() {
                    if target == tile {
                        indices[count] = i;
                        count += 1;
                    }
                }
                let offset = (keyed_seed(id, step as u64, tile as u64, 0x0053_504C_4954)
                    % count as u64) as usize;
                let (grants, debit) = split(rooms[0][tile], count, offset);
                if count > 1 && debit < HARVEST * count as u16 {
                    contested_cells += 1;
                }
                rooms[0][tile] -= debit;
                for k in 0..count {
                    claims[indices[k]] = grants[k];
                    neighbors[indices[k]] = (count - 1) as u8;
                }
            }
        } else {
            for (i, &tile) in destinations[..n].iter().enumerate() {
                claims[i] = rooms[i][tile].min(HARVEST);
                rooms[i][tile] -= claims[i];
            }
        }
        for (i, &tile) in destinations[..n].iter().enumerate() {
            positions[i] = tile;
            let hazard_cost = tiles[tile].hazard * 0.85;
            totals[i] += f32::from(claims[i]) / f32::from(RESOURCE_SCALE) * 3.0
                - hazard_cost
                - 0.10
                - if actions[i] != 0 { 0.02 } else { 0.0 };
            participants[i].moves.push(Move {
                action: actions[i],
                destination: tile as u8,
                harvest: claims[i],
                hazard_cost,
                utility: totals[i],
                neighbors: neighbors[i],
            });
        }
    }
    Scene {
        id,
        tick,
        mode,
        anchor,
        tiles: tiles.to_vec(),
        participants,
        direct_transfers: Vec::new(),
        contested_cells,
        starting_food,
        remaining_food: rooms[..room_count]
            .iter()
            .flatten()
            .map(|&v| u32::from(v))
            .sum(),
    }
}

pub(crate) fn execute(
    population: &mut [Organism],
    index: &BTreeMap<u64, usize>,
    waking_world: &World,
    roster: &SharedDreamSession,
    config: &RunConfig,
    learn: bool,
) -> Option<Scene> {
    let mut remembered = Vec::with_capacity(8);
    for fragment in &roster.fragments {
        let org = &population[*index.get(&fragment.contributor_id)?];
        if let Some(m) = org
            .memories
            .iter()
            .find(|m| m.id == fragment.memory_id && m.source_id == fragment.source_id)
            && let Some(observation) = m.observation
            && !remembered.iter().any(|p: &Provenance| {
                p.observation.x == observation.x && p.observation.y == observation.y
            })
        {
            remembered.push(Provenance {
                memory_id: m.id,
                source_id: m.source_id,
                original_tick: m.created_tick,
                observation,
            });
        }
    }
    let anchor = *remembered.first()?;
    let origin = anchor.observation;
    let mut members = Vec::with_capacity(MAX_PARTICIPANTS);
    for &id in &roster.participant_ids {
        let org = &population[*index.get(&id)?];
        // Wrap relative to the original scene anchor, then project distant axes
        // deterministically onto the boundary of the smaller synthetic habitat.
        let offset = |start: u16, end: u16, span: u16| {
            let span = i32::from(span);
            ((i32::from(end) - i32::from(start) + span / 2).rem_euclid(span) - span / 2)
                .clamp(-3, 3)
        };
        let x = offset(origin.x, org.x, config.world_width);
        let y = offset(origin.y, org.y, config.world_height);
        members.push(Agent {
            id,
            start: (CENTER as i32 + y * SIDE as i32 + x) as usize,
            risk: org.genome.risk_sensitivity,
            crowd_aversion: 0.015 + 0.08 * (1.0 - org.genome.sociality),
            preference: org.q_values,
        });
    }
    let tiles = counterfactual::scene_tiles(&remembered, config, roster.id, Distortion::None);
    let mut scene = run(
        roster.id,
        roster.tick,
        config.shared_mode,
        anchor,
        tiles,
        members,
    );
    if config.shared_mode == SharedMode::ExchangeControl {
        // Match the scene roster and simulated decision count, but only a direct
        // bounded trace exchange can affect waking behavior in this comparator.
        if learn {
            let outbound: Vec<Option<Memory>> = scene
                .participants
                .iter()
                .map(|p| population[index[&p.id]].memories.back().cloned())
                .collect();
            for (i, donor) in scene.participants.iter().enumerate() {
                let receiver = &scene.participants[(i + 1) % scene.participants.len()];
                if let Some(memory) = &outbound[i]
                    && memory::insert_transferred(
                        &mut population[index[&receiver.id]],
                        memory.clone(),
                        config,
                    )
                {
                    scene.direct_transfers.push(Transfer {
                        donor: donor.id,
                        receiver: receiver.id,
                        memory_id: memory.id,
                        original_source: memory.source_id,
                        original_tick: memory.created_tick,
                    });
                }
            }
        }
    } else if learn {
        for participant in &mut scene.participants {
            let org = &mut population[index[&participant.id]];
            let first_step = &participant.moves[0];
            let utility = participant.moves[HORIZON - 1].utility;
            // Only consolidate personally earned roll-out returns, not group
            // average rewards or another participant's action.
            let (dx, dy) = [(0, 0), (0, -1), (1, 0), (0, 1), (-1, 0)][first_step.action as usize];
            let x = (i32::from(org.x) + dx).rem_euclid(i32::from(waking_world.width)) as u16;
            let y = (i32::from(org.y) + dy).rem_euclid(i32::from(waking_world.height)) as u16;
            if utility > 0.14 && first_step.harvest > 0 && waking_world.hazard_at(x, y) <= 0.12 {
                let q = &mut org.q_values[first_step.action as usize];
                let previous = *q;
                *q = (*q + (0.10 * org.genome.learning_rate * utility).min(0.03)).clamp(-4.0, 4.0);
                participant.applied_delta = *q - previous;
            }
        }
    }
    Some(scene)
}

pub(crate) fn record(history: &mut VecDeque<Scene>, scene: Scene) {
    if history.len() == HISTORY_LIMIT {
        history.pop_front();
    }
    history.push_back(scene);
}

impl Scene {
    pub(crate) fn valid(&self, config: &RunConfig, tick: u64) -> bool {
        self.tick <= tick
            && self.mode == config.shared_mode
            && self.mode != SharedMode::Replay
            && (2..=4).contains(&self.participants.len())
            && self.participants.windows(2).all(|w| w[0].id < w[1].id)
            && self.anchor.observation.valid(config)
            && self.anchor.original_tick <= self.tick
            && self.tiles.len() == TILE_COUNT
            && self.tiles.iter().all(|t| {
                (0.0..=1.0).contains(&t.food)
                    && (0.0..=1.0).contains(&t.hazard)
                    && [t.food_source, t.hazard_source]
                        .iter()
                        .flatten()
                        .all(|p| p.original_tick <= self.tick && p.observation.valid(config))
            })
            && self.participants.iter().all(|p| {
                usize::from(p.start) < TILE_COUNT
                    && p.moves.len() == HORIZON
                    && (0.0..=0.03001).contains(&p.applied_delta)
                    && p.moves.iter().all(|m| {
                        m.action < 5
                            && usize::from(m.destination) < TILE_COUNT
                            && m.harvest <= HARVEST
                            && m.hazard_cost.is_finite()
                            && m.utility.is_finite()
                            && usize::from(m.neighbors) < self.participants.len()
                    })
            })
            && self.direct_transfers.len() <= self.participants.len()
            && (self.mode == SharedMode::ExchangeControl || self.direct_transfers.is_empty())
            && self.direct_transfers.iter().all(|r| {
                r.donor != r.receiver
                    && r.original_tick <= self.tick
                    && self.participants.iter().any(|p| p.id == r.donor)
                    && self.participants.iter().any(|p| p.id == r.receiver)
            })
            && self.ledger_valid()
    }

    fn ledger_valid(&self) -> bool {
        let n = self.participants.len();
        let shared = self.mode == SharedMode::SharedHabitat;
        let (mut rooms, room_count) = initial_food_rooms(self.id, self.mode, &self.tiles, n);
        let starting: u32 = rooms[..room_count]
            .iter()
            .flatten()
            .map(|&v| u32::from(v))
            .sum();
        let mut contested = 0_u16;
        if starting != self.starting_food {
            return false;
        }
        for step in 0..HORIZON {
            let mut counts = [0_u8; TILE_COUNT];
            let mut debits = [0_u16; TILE_COUNT];
            for (i, p) in self.participants.iter().enumerate() {
                let m = &p.moves[step];
                let previous = if step == 0 {
                    p.start
                } else {
                    p.moves[step - 1].destination
                };
                let tile = usize::from(m.destination);
                if counterfactual::destination(usize::from(previous), m.action) != tile {
                    return false;
                }
                if shared {
                    counts[tile] += 1;
                    debits[tile] += m.harvest;
                } else {
                    if m.harvest != rooms[i][tile].min(HARVEST) || m.neighbors != 0 {
                        return false;
                    }
                    rooms[i][tile] -= m.harvest;
                }
            }
            if shared {
                for (tile, &count) in counts.iter().enumerate().filter(|&(_, c)| *c > 0) {
                    let i = usize::from(count);
                    let offset = (keyed_seed(self.id, step as u64, tile as u64, 0x0053_504C_4954)
                        % i as u64) as usize;
                    let (expected, debit) = split(rooms[0][tile], i, offset);
                    if debit != debits[tile] {
                        return false;
                    }
                    let mut claims = self
                        .participants
                        .iter()
                        .map(|p| &p.moves[step])
                        .filter(|m| usize::from(m.destination) == tile);
                    if !claims
                        .by_ref()
                        .zip(expected)
                        .all(|(m, grant)| m.harvest == grant && m.neighbors == count - 1)
                    {
                        return false;
                    }
                    if count > 1 && debit < HARVEST * u16::from(count) {
                        contested += 1;
                    }
                    rooms[0][tile] -= debit;
                }
            }
        }
        let remaining: u32 = rooms[..room_count]
            .iter()
            .flatten()
            .map(|&v| u32::from(v))
            .sum();
        remaining == self.remaining_food && contested == self.contested_cells
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::WakingObservation;

    fn test_agent(id: u64) -> Agent {
        Agent {
            id,
            start: CENTER,
            risk: 0.8,
            crowd_aversion: 0.0,
            preference: [1.0, 0.0, 0.0, 0.0, 0.0],
        }
    }

    #[test]
    fn shared_depletion_changes_independent_outcomes_and_is_order_independent() {
        let anchor = Provenance {
            memory_id: 1,
            source_id: 1,
            original_tick: 1,
            observation: WakingObservation {
                x: 0,
                y: 0,
                food: 0.17,
                hazard: 0.0,
            },
        };
        let mut tiles = [Tile {
            food: 0.0,
            hazard: 1.0,
            food_source: None,
            hazard_source: None,
        }; TILE_COUNT];
        tiles[CENTER] = Tile {
            food: 0.17,
            hazard: 0.0,
            food_source: Some(anchor),
            hazard_source: Some(anchor),
        };
        let a = test_agent(1);
        let b = test_agent(2);
        let shared = run(7, 3, SharedMode::SharedHabitat, anchor, tiles, vec![a, b]);
        let reversed = run(7, 3, SharedMode::SharedHabitat, anchor, tiles, vec![b, a]);
        let independent = run(7, 3, SharedMode::IsolatedRooms, anchor, tiles, vec![a, b]);
        assert_eq!(shared, reversed);
        assert_eq!(shared.contested_cells, HORIZON as u16);
        assert_eq!(shared.starting_food, 1700);
        assert_eq!(shared.remaining_food, 0);
        assert_eq!(shared.participants[0].moves[0].harvest, 850);
        assert_eq!(shared.participants[1].moves[0].neighbors, 1);
        assert_eq!(independent.contested_cells, 0);
        assert_eq!(independent.starting_food, 3400);
        assert_eq!(independent.participants[0].moves[0].harvest, 1200);
        assert!(shared.valid(
            &RunConfig {
                shared_mode: SharedMode::SharedHabitat,
                ..Default::default()
            },
            3
        ));
    }

    #[test]
    fn matched_group_supplies_and_arm_boundaries_persist_through_resume() {
        use crate::{
            model::FACTORIAL_ARMS,
            persistence::{load_checkpoint, save_checkpoint},
            sim::Simulation,
        };
        let cfg = RunConfig {
            population: 20,
            dream_interval: 4,
            shared_mode: SharedMode::SharedHabitat,
            ..Default::default()
        };
        let mut shared = Simulation::new(cfg.clone(), FACTORIAL_ARMS[12]).unwrap();
        let mut partitioned = Simulation::new(
            RunConfig {
                shared_mode: SharedMode::PartitionedRooms,
                ..cfg.clone()
            },
            FACTORIAL_ARMS[12],
        )
        .unwrap();
        let mut direct = Simulation::new(
            RunConfig {
                shared_mode: SharedMode::ExchangeControl,
                ..cfg.clone()
            },
            FACTORIAL_ARMS[13],
        )
        .unwrap();
        let mut disabled = Simulation::new(cfg, FACTORIAL_ARMS[7]).unwrap();
        for _ in 0..72 {
            shared.step();
            partitioned.step();
            direct.step();
            disabled.step();
        }
        assert!(shared.stats.collective_scenes > 0);
        assert!(shared.stats.collective_contested_cells > 0);
        assert_eq!(shared.world.food, partitioned.world.food);
        assert_eq!(
            serde_json::to_vec(&shared.population).unwrap(),
            serde_json::to_vec(&partitioned.population).unwrap()
        );
        assert_eq!(
            shared.stats.collective_steps,
            partitioned.stats.collective_steps
        );
        for (s, p) in shared
            .collective_history
            .iter()
            .zip(&partitioned.collective_history)
        {
            assert_eq!(s.id, p.id);
            assert_eq!(s.starting_food, p.starting_food);
            assert_eq!(
                s.participants.iter().map(|a| a.id).collect::<Vec<_>>(),
                p.participants.iter().map(|a| a.id).collect::<Vec<_>>()
            );
            assert!(p.valid(&partitioned.config, partitioned.tick));
        }
        assert_eq!(partitioned.stats.collective_contested_cells, 0);
        assert_eq!(shared.stats.collective_consolidations, 0);
        assert_eq!(disabled.stats.collective_scenes, 0);
        assert!(direct.stats.collective_trace_transfers > 0);
        assert_eq!(direct.stats.collective_consolidations, 0);
        assert!(
            direct
                .collective_history
                .iter()
                .all(|s| s.valid(&direct.config, direct.tick))
        );
        let mut invalid = shared.collective_history[0].clone();
        invalid.participants[0].moves[0].destination =
            ((usize::from(invalid.participants[0].moves[0].destination) + 1) % TILE_COUNT) as u8;
        assert!(!invalid.valid(&shared.config, shared.tick));
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("collective.json");
        save_checkpoint(&path, &shared).unwrap();
        let mut resumed = load_checkpoint(path).unwrap();
        for _ in 0..16 {
            shared.step();
            resumed.step();
        }
        assert_eq!(
            serde_json::to_vec(&shared).unwrap(),
            serde_json::to_vec(&resumed).unwrap()
        );
    }

    #[test]
    fn integer_remainder_allocation_never_duplicates_resource() {
        for n in 1..=MAX_PARTICIPANTS {
            for offset in 0..n {
                for food in [0, 1, 3, 1199, 1200, 1607, 4799, 4800] {
                    let (grants, debit) = split(food, n, offset);
                    assert!(debit <= food);
                    assert!(grants.iter().all(|&v| v <= HARVEST));
                    assert_eq!(grants.into_iter().sum::<u16>(), debit);
                }
            }
        }
    }
}

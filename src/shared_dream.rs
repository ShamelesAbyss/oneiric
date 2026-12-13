use crate::model::{Cue, Organism, RunConfig, SharedDreamFragment, SharedDreamSession, Treatment};
use crate::rng::keyed_seed;
use std::collections::{BTreeMap, BTreeSet};

const MIN_SOCIALITY: f32 = 0.25;
const MAX_PARTICIPANTS: usize = 4;
const MAX_FRAGMENTS_PER_PARTICIPANT: usize = 2;
const MAX_SHARED_SESSIONS_PER_INTERVAL: usize = 1_024;
const SOCIAL_DISTANCE: u32 = 6;

/// Build deterministic, bounded shared scenes from nearby participants' stored memory fragments.
/// Shared fragments remain in the scene record; they are not copied into another organism's waking
/// memory store. If learning is enabled, every participant receives the same bounded policy updates.
pub fn compose(
    population: &mut [Organism],
    tick: u64,
    config: &RunConfig,
    treatment: Treatment,
) -> Vec<SharedDreamSession> {
    let active = treatment.active();
    if !active.shared_scene || config.dream_node_budget == 0 {
        return Vec::new();
    }

    let mut order: Vec<usize> = (0..population.len()).collect();
    order.sort_by_key(|&i| population[i].id);
    let cell_count = config.world_width as usize * config.world_height as usize;
    let mut nearby_by_cell = vec![BTreeSet::<u64>::new(); cell_count];
    let mut index_by_id = BTreeMap::new();
    for &idx in &order {
        let organism = &population[idx];
        if organism.genome.sociality >= MIN_SOCIALITY {
            let cell = organism.y as usize * config.world_width as usize + organism.x as usize;
            nearby_by_cell[cell].insert(organism.id);
            index_by_id.insert(organism.id, idx);
        }
    }
    let mut assigned = BTreeSet::new();
    let mut sessions = Vec::new();

    for &anchor_idx in &order {
        if sessions.len() >= MAX_SHARED_SESSIONS_PER_INTERVAL {
            break;
        }
        let anchor = &population[anchor_idx];
        if assigned.contains(&anchor.id) || anchor.genome.sociality < MIN_SOCIALITY {
            continue;
        }
        let mut members = vec![anchor_idx];
        for distance in 0..=SOCIAL_DISTANCE {
            let mut cells = BTreeSet::new();
            let span = distance as i32;
            for dy in -span..=span {
                for dx in -span..=span {
                    if dx.unsigned_abs() + dy.unsigned_abs() != distance {
                        continue;
                    }
                    let x = (anchor.x as i32 + dx).rem_euclid(config.world_width as i32) as usize;
                    let y = (anchor.y as i32 + dy).rem_euclid(config.world_height as i32) as usize;
                    cells.insert(y * config.world_width as usize + x);
                }
            }
            let mut shell_ids = BTreeSet::new();
            for cell in cells {
                for candidate_id in nearby_by_cell[cell].iter().take(MAX_PARTICIPANTS) {
                    if *candidate_id == anchor.id || assigned.contains(candidate_id) {
                        continue;
                    }
                    let candidate = &population[index_by_id[candidate_id]];
                    if toroidal_distance(anchor, candidate, config) == distance {
                        shell_ids.insert(*candidate_id);
                    }
                }
            }
            for candidate_id in shell_ids {
                if members.len() == MAX_PARTICIPANTS {
                    break;
                }
                members.push(index_by_id[&candidate_id]);
            }
            if members.len() == MAX_PARTICIPANTS {
                break;
            }
        }
        if members.len() < 2 {
            continue;
        }

        let mut participant_ids: Vec<u64> = members.iter().map(|&i| population[i].id).collect();
        participant_ids.sort_unstable();
        assigned.extend(participant_ids.iter().copied());

        let mut pool: Vec<(u64, crate::model::Memory)> = members
            .iter()
            .flat_map(|&i| {
                let contributor_id = population[i].id;
                population[i]
                    .memories
                    .iter()
                    .rev()
                    .take(MAX_FRAGMENTS_PER_PARTICIPANT)
                    .cloned()
                    .map(move |memory| (contributor_id, memory))
            })
            .collect();
        pool.sort_by(|(left_contributor, left), (right_contributor, right)| {
            right
                .salience
                .total_cmp(&left.salience)
                .then_with(|| right.created_tick.cmp(&left.created_tick))
                .then_with(|| left_contributor.cmp(right_contributor))
                .then_with(|| left.id.cmp(&right.id))
        });
        pool.truncate(config.dream_node_budget);

        let fragments: Vec<SharedDreamFragment> = pool
            .into_iter()
            .map(|(contributor_id, memory)| SharedDreamFragment {
                contributor_id,
                source_id: memory.source_id,
                memory_id: memory.id,
                cue: memory.cue,
                action: memory.action,
                valence: memory.valence,
                salience: memory.salience,
                symbol: memory.symbol,
            })
            .collect();
        if fragments.is_empty() {
            assigned.retain(|id| !participant_ids.contains(id));
            continue;
        }

        for &idx in &members {
            let organism = &population[idx];
            let cell = organism.y as usize * config.world_width as usize + organism.x as usize;
            nearby_by_cell[cell].remove(&organism.id);
        }

        if active.shared_scene_updates {
            for &idx in &members {
                for fragment in &fragments {
                    let q = &mut population[idx].q_values[fragment.action.min(4) as usize];
                    let delta = if fragment.cue == Cue::Threat {
                        -0.06 * fragment.salience.max(0.0)
                    } else {
                        0.018 * fragment.valence * fragment.salience
                    };
                    *q = (*q + delta).clamp(-4.0, 4.0);
                }
            }
        }

        sessions.push(SharedDreamSession {
            id: keyed_seed(config.seed, tick, participant_ids[0], 0x5348_4152_4544),
            tick,
            participant_ids,
            fragments,
            learning_applied: active.shared_scene_updates,
        });
    }
    sessions
}

fn toroidal_distance(a: &Organism, b: &Organism, config: &RunConfig) -> u32 {
    let raw_dx = a.x.abs_diff(b.x);
    let raw_dy = a.y.abs_diff(b.y);
    let dx = raw_dx.min(config.world_width - raw_dx);
    let dy = raw_dy.min(config.world_height - raw_dy);
    dx as u32 + dy as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FACTORIAL_ARMS, Memory, RunConfig};
    use crate::sim::Simulation;

    #[test]
    fn nearby_group_shares_bounded_provenance_without_copying_waking_memory() {
        let config = RunConfig {
            seed: 71,
            population: 3,
            world_width: 16,
            world_height: 16,
            memory_capacity: 8,
            dream_node_budget: 3,
            ..Default::default()
        };
        let mut sim = Simulation::new(config.clone(), FACTORIAL_ARMS[7]).unwrap();
        for (index, organism) in sim.population.iter_mut().enumerate() {
            organism.x = if index < 2 { index as u16 + 1 } else { 12 };
            organism.y = if index < 2 { 1 } else { 12 };
            organism.genome.sociality = 0.8;
            organism.memories.push_back(Memory {
                id: 500 + organism.id,
                cue: if index == 0 {
                    Cue::Threat
                } else {
                    Cue::Resource
                },
                action: index as u8,
                valence: if index == 0 { -1.0 } else { 0.8 },
                salience: 0.9 - index as f32 * 0.1,
                created_tick: 10,
                observation: None,
                source_id: organism.id,
                symbol: index as u16 + 1,
            });
        }
        let before: Vec<_> = sim.population.iter().map(|o| o.memories.len()).collect();
        let mut twin_population = sim.population.clone();
        let treatment = Treatment {
            dreams: true,
            exchange: false,
            learning: false,
            shared_dreams: true,
            trace_storage: true,
        };
        let sessions = compose(&mut sim.population, 12, &config, treatment);
        let twin_sessions = compose(&mut twin_population, 12, &config, treatment);
        assert_eq!(sessions.len(), 1);
        assert_eq!(
            serde_json::to_vec(&sessions).unwrap(),
            serde_json::to_vec(&twin_sessions).unwrap()
        );
        assert_eq!(sessions[0].participant_ids, vec![0, 1]);
        assert_eq!(sessions[0].fragments.len(), 2);
        assert!(sessions[0].fragments.len() <= config.dream_node_budget);
        assert!(sessions[0].fragments.iter().all(|f| f.contributor_id < 2));
        assert!(!sessions[0].learning_applied);
        assert_eq!(
            before,
            sim.population
                .iter()
                .map(|o| o.memories.len())
                .collect::<Vec<_>>()
        );
        assert!(sim.population.iter().all(|o| o.q_values == [0.0; 5]));

        let mut disabled_population = sim.population.clone();
        let disabled_sessions = compose(
            &mut disabled_population,
            12,
            &config,
            Treatment {
                trace_storage: false,
                ..treatment
            },
        );
        assert!(disabled_sessions.is_empty());
        assert_eq!(
            before,
            disabled_population
                .iter()
                .map(|o| o.memories.len())
                .collect::<Vec<_>>()
        );

        let mut learned_population = sim.population.clone();
        let learned_sessions = compose(
            &mut learned_population,
            12,
            &config,
            Treatment {
                learning: true,
                ..treatment
            },
        );
        assert!(learned_sessions[0].learning_applied);
        assert!(
            learned_population
                .iter()
                .take(2)
                .any(|o| o.q_values != [0.0; 5])
        );
        assert_eq!(
            before,
            learned_population
                .iter()
                .map(|o| o.memories.len())
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn disabled_or_awake_shared_dream_condition_is_inert() {
        let config = RunConfig::default();
        let mut sim = Simulation::new(config.clone(), FACTORIAL_ARMS[0]).unwrap();
        assert!(
            compose(
                &mut sim.population,
                0,
                &config,
                Treatment {
                    dreams: false,
                    exchange: true,
                    learning: true,
                    shared_dreams: true,
                    trace_storage: true,
                }
            )
            .is_empty()
        );
    }
}

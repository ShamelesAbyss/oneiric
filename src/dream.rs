use crate::model::{DreamNode, Organism, RunConfig, SimStats, Treatment};
use crate::rng::{DetRng, keyed_seed};

#[derive(Clone, Debug, Default)]
pub struct DreamReport {
    pub nodes: usize,
    pub recursive_nodes: usize,
    pub maximum_depth: u8,
    pub threat_fragments: usize,
    pub trace: Vec<DreamNode>,
}

/// Replay is an explicitly programmed offline process over an organism's recorded event traces.
/// Its node count and depth are hard-capped; it is not a claim about subjective dreaming.
pub fn replay(
    org: &mut Organism,
    tick: u64,
    config: &RunConfig,
    treatment: Treatment,
    stats: &mut SimStats,
) -> DreamReport {
    let active = treatment.active();
    if !active.solo_replay || org.memories.is_empty() || config.dream_node_budget == 0 {
        return DreamReport::default();
    }
    stats.dream_sessions += 1;
    let len = org.memories.len();
    let mut rng = DetRng::new(keyed_seed(config.seed, tick, org.id, 0x0044_5245_414D));
    let first = rng.index(len);
    let mut stack = vec![(first, 0u8, None::<u64>)];
    let mut report = DreamReport::default();
    let mut visited = vec![false; len];

    while let Some((idx, depth, parent_id)) = stack.pop() {
        if report.nodes >= config.dream_node_budget {
            break;
        }
        let Some(memory) = org.memories.get(idx).cloned() else {
            continue;
        };
        visited[idx] = true;
        let node_id = keyed_seed(
            config.seed,
            tick,
            org.id ^ memory.id,
            report.nodes as u64 ^ 0x4E4F_4445,
        );
        report.nodes += 1;
        report.maximum_depth = report.maximum_depth.max(depth);
        if depth > 0 {
            report.recursive_nodes += 1;
        }
        if memory.cue == crate::model::Cue::Threat {
            report.threat_fragments += 1;
        }
        *stats.symbol_counts.entry(memory.symbol).or_default() += 1;
        report.trace.push(DreamNode {
            id: node_id,
            parent_id,
            organism_id: org.id,
            memory_id: memory.id,
            tick,
            cue: memory.cue,
            action: memory.action,
            valence: memory.valence,
            symbol: memory.symbol,
            depth,
        });

        // A threat trace rehearses its recorded action's risk cost; a resource trace replays its
        // recorded reward proxy. These bounded Q-value changes are the explicit waking influence.
        if active.solo_replay_updates {
            let q = &mut org.q_values[memory.action.min(4) as usize];
            let delta = if memory.cue == crate::model::Cue::Threat {
                -0.08 * memory.salience.max(0.0)
            } else {
                0.025 * memory.valence * memory.salience
            };
            *q = (*q + delta).clamp(-4.0, 4.0);
        }

        if depth < config.recursion_depth && report.nodes < config.dream_node_budget {
            // Follow the next memory sharing a symbol, then the next cue-matched trace.
            let next = (0..len)
                .find(|&candidate| {
                    !visited[candidate] && org.memories[candidate].symbol == memory.symbol
                })
                .or_else(|| {
                    (0..len).find(|&candidate| {
                        !visited[candidate] && org.memories[candidate].cue == memory.cue
                    })
                });
            if let Some(next_idx) = next {
                stack.push((next_idx, depth + 1, Some(node_id)));
            }
        }
    }
    stats.dream_nodes += report.nodes as u64;
    stats.recursive_nodes += report.recursive_nodes as u64;
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Cue, Genome, Memory};
    use std::collections::VecDeque;

    #[test]
    fn replay_obeys_node_and_depth_budgets() {
        let mut org = Organism {
            id: 1,
            parent_id: None,
            x: 0,
            y: 0,
            energy: 5.0,
            age: 0,
            genome: Genome {
                exploration: 0.1,
                risk_sensitivity: 0.4,
                sociality: 0.5,
                learning_rate: 0.1,
            },
            memories: (0..6)
                .map(|i| Memory {
                    id: i,
                    cue: Cue::Threat,
                    action: (i % 5) as u8,
                    valence: -1.0,
                    salience: 0.8,
                    created_tick: 0,
                    observation: None,
                    source_id: 1,
                    symbol: 2,
                })
                .collect::<VecDeque<_>>(),
            q_values: [0.0; 5],
            last_action: 0,
            waking_action_counts: [0; 5],
            food_collected: 0,
            threats_encountered: 0,
        };
        let cfg = RunConfig {
            dream_node_budget: 5,
            recursion_depth: 2,
            ..Default::default()
        };
        let mut stats = SimStats::default();
        let treatment = Treatment {
            dreams: true,
            exchange: false,
            learning: true,
            shared_dreams: false,
            trace_storage: true,
        };
        let r = replay(&mut org, 12, &cfg, treatment, &mut stats);
        assert!(r.nodes <= 5);
        assert!(r.maximum_depth <= 2);
        assert_eq!(r.recursive_nodes, r.nodes.saturating_sub(1));
        assert_eq!(r.trace.len(), r.nodes);
        assert_eq!(r.trace.last().unwrap().depth, r.maximum_depth);

        assert_eq!(r.nodes, 3);
        let unique: std::collections::BTreeSet<_> = r.trace.iter().map(|n| n.memory_id).collect();
        assert_eq!(r.nodes, unique.len());

        let before = serde_json::to_vec(&org).unwrap();
        let mut disabled_stats = SimStats::default();
        let disabled = replay(
            &mut org,
            13,
            &cfg,
            Treatment {
                trace_storage: false,
                ..treatment
            },
            &mut disabled_stats,
        );
        assert_eq!(disabled.nodes, 0);
        assert_eq!(disabled_stats.dream_nodes, 0);
        assert_eq!(serde_json::to_vec(&org).unwrap(), before);
    }
}

use crate::model::{Cue, Memory, Organism, RunConfig};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug)]
pub struct Experience {
    pub cue: Cue,
    pub action: u8,
    pub valence: f32,
    pub salience: f32,
    pub tick: u64,
    pub observation: Option<crate::model::WakingObservation>,
    pub source_id: u64,
    pub symbol: u16,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Recall {
    pub action_bias: [f32; 5],
    pub matches: u32,
}

pub fn encode(org: &mut Organism, event: Experience, config: &RunConfig) {
    if config.memory_capacity == 0 {
        return;
    }
    let id = crate::rng::keyed_seed(
        event.source_id,
        event.tick,
        event.action as u64,
        event.symbol as u64,
    );
    if org
        .memories
        .iter()
        .any(|m| m.id == id && m.source_id == event.source_id)
    {
        return;
    }
    org.memories.push_back(Memory {
        id,
        cue: event.cue,
        action: event.action.min(4),
        valence: event.valence.clamp(-2.0, 2.0),
        salience: event.salience.clamp(0.0, 1.0),
        created_tick: event.tick,
        observation: event.observation,
        source_id: event.source_id,
        symbol: event.symbol,
    });
    while org.memories.len() > config.memory_capacity {
        org.memories.pop_front();
    }
}

/// Retrieve cue-matched traces. Salience decays with age; source information remains inspectable.
pub fn recall(org: &Organism, cue: Cue, now: u64) -> Recall {
    let mut result = Recall::default();
    for m in &org.memories {
        if m.cue != cue {
            continue;
        }
        let age = now.saturating_sub(m.created_tick) as f32;
        let freshness = 1.0 / (1.0 + age * 0.002);
        let weight = m.salience * freshness * m.valence;
        result.action_bias[m.action.min(4) as usize] += weight;
        result.matches += 1;
    }
    result
}

pub fn decay(org: &mut Organism) {
    for memory in &mut org.memories {
        memory.salience *= 0.997;
    }
    org.memories.retain(|m| m.salience >= 0.025);
}

pub fn insert_transferred(receiver: &mut Organism, mut memory: Memory, config: &RunConfig) -> bool {
    if config.memory_capacity == 0 {
        return false;
    }
    if receiver
        .memories
        .iter()
        .any(|m| m.id == memory.id && m.source_id == memory.source_id)
    {
        return false;
    }
    if receiver.memories.len() >= config.memory_capacity
        && let Some((idx, _)) = receiver
            .memories
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.salience.total_cmp(&b.1.salience))
    {
        receiver.memories.remove(idx);
    }
    memory.salience *= 0.8;
    receiver.memories.push_back(memory);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Genome, Organism};
    use std::collections::VecDeque;

    fn organism() -> Organism {
        Organism {
            id: 1,
            parent_id: None,
            x: 0,
            y: 0,
            energy: 3.0,
            age: 0,
            genome: Genome {
                exploration: 0.1,
                risk_sensitivity: 0.5,
                sociality: 0.5,
                learning_rate: 0.1,
            },
            memories: VecDeque::new(),
            q_values: [0.0; 5],
            last_action: 0,
            waking_action_counts: [0; 5],
            food_collected: 0,
            threats_encountered: 0,
        }
    }

    #[test]
    fn capacity_decay_and_cue_recall_are_bounded() {
        let cfg = RunConfig {
            memory_capacity: 2,
            ..Default::default()
        };
        let mut org = organism();
        for tick in 0..4 {
            encode(
                &mut org,
                Experience {
                    observation: None,
                    cue: Cue::Threat,
                    action: 2,
                    valence: -1.0,
                    salience: 1.0,
                    tick,
                    source_id: 1,
                    symbol: 2,
                },
                &cfg,
            );
        }
        assert!(org.memories.len() <= 2);
        assert!(recall(&org, Cue::Threat, 5).matches > 0);
        decay(&mut org);
    }
}

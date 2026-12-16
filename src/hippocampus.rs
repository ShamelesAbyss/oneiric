//! Bounded associations over actual observations. Synthetic evidence is a separate type.
use crate::model::{Cue, Memory, WakingObservation};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Key {
    pub source: u64,
    pub id: u64,
}
impl Key {
    pub fn of(m: &Memory) -> Self {
        Self {
            source: m.source_id,
            id: m.id,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origin {
    Personal,
    Social,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Episode {
    pub memory: Memory,
    pub origin: Origin,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Relation {
    Temporal,
    Spatial,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: Key,
    pub to: Key,
    pub relation: Relation,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    pub x: u16,
    pub y: u16,
    pub cue: Cue,
    /// Every aggregate is recomputed from these exact retained observations (at most four).
    pub support: VecDeque<Episode>,
}
/// Inferences and synthetic events deliberately cannot be passed to observe().
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum NonWakingEvidence {
    Inference {
        parents: Vec<Key>,
        predicted_utility: f32,
    },
    Synthetic {
        scene_id: u64,
        tick: u64,
        predicted_utility: f32,
    },
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Store {
    pub working: VecDeque<Key>,
    pub episodes: VecDeque<Episode>,
    pub patterns: VecDeque<Pattern>,
    pub edges: VecDeque<Edge>,
    pub non_waking: VecDeque<NonWakingEvidence>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget {
    pub working: usize,
    pub episodes: usize,
    pub patterns: usize,
    pub edges: usize,
}
impl Default for Budget {
    fn default() -> Self {
        Self {
            working: 8,
            episodes: 16,
            patterns: 4,
            edges: 96,
        }
    }
}
impl Budget {
    pub fn validate(self) -> Result<()> {
        ensure!(
            self.working <= 8
                && (1..=64).contains(&self.episodes)
                && self.working <= self.episodes
                && self.patterns <= 16
                && self.edges <= 128,
            "invalid cognitive memory budget"
        );
        Ok(())
    }
}
impl Store {
    pub fn observe(&mut self, owner: u64, memory: Memory, budget: Budget) {
        let key = Key::of(&memory);
        if self.episodes.iter().any(|e| Key::of(&e.memory) == key) {
            return;
        }
        let origin = if memory.source_id == owner {
            Origin::Personal
        } else {
            Origin::Social
        };
        let episode = Episode { memory, origin };
        if origin == Origin::Personal
            && let Some(previous) = self.episodes.iter().rev().find(|e| {
                e.origin == Origin::Personal && e.memory.created_tick <= episode.memory.created_tick
            })
        {
            self.edges.push_back(Edge {
                from: Key::of(&previous.memory),
                to: key,
                relation: Relation::Temporal,
            });
        }
        if let Some(obs) = episode.memory.observation {
            // Iterate a hard-bounded episodic store; no population-wide or unbounded graph search.
            for other in &self.episodes {
                if other
                    .memory
                    .observation
                    .is_some_and(|o| o.x == obs.x && o.y == obs.y)
                {
                    self.edges.push_back(Edge {
                        from: Key::of(&other.memory),
                        to: key,
                        relation: Relation::Spatial,
                    });
                }
            }
            if budget.patterns > 0 {
                let index = self
                    .patterns
                    .iter()
                    .position(|p| p.x == obs.x && p.y == obs.y && p.cue == episode.memory.cue);
                let mut pattern = index
                    .and_then(|i| self.patterns.remove(i))
                    .unwrap_or(Pattern {
                        x: obs.x,
                        y: obs.y,
                        cue: episode.memory.cue,
                        support: VecDeque::new(),
                    });
                // Rolling support forgets obsolete evidence without losing the provenance of any retained value.
                if !pattern.support.iter().any(|e| Key::of(&e.memory) == key) {
                    pattern.support.push_back(episode.clone());
                }
                while pattern.support.len() > 4 {
                    pattern.support.pop_front();
                }
                self.patterns.push_back(pattern);
                while self.patterns.len() > budget.patterns {
                    self.patterns.pop_front();
                }
            }
        }
        self.episodes.push_back(episode);
        while self.episodes.len() > budget.episodes {
            self.episodes.pop_front();
        }
        self.working.push_back(key);
        while self.working.len() > budget.working {
            self.working.pop_front();
        }
        let retained = self.keys();
        self.working.retain(|k| retained.contains(k));
        self.edges
            .retain(|e| retained.contains(&e.from) && retained.contains(&e.to));
        while self.edges.len() > budget.edges {
            self.edges.pop_front();
        }
    }
    fn keys(&self) -> BTreeSet<Key> {
        self.episodes
            .iter()
            .chain(self.patterns.iter().flat_map(|p| p.support.iter()))
            .map(|e| Key::of(&e.memory))
            .collect()
    }
    /// Spatial/contextual cue conjunction. Synthetic evidence is never read here.
    pub fn retrieve(
        &self,
        observation: WakingObservation,
        tick: u64,
        displaced: bool,
        width: u16,
    ) -> f32 {
        let x = if displaced {
            (observation.x + width / 2) % width
        } else {
            observation.x
        };
        let cue = if observation.hazard > 0.10 {
            Cue::Threat
        } else if observation.food > 0.46 {
            Cue::Resource
        } else {
            Cue::Scarcity
        };
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        // Deduplicate exact source/record pairs shared between episodes and consolidated support.
        let mut seen = BTreeSet::new();
        let mut matched = BTreeSet::new();
        for e in self
            .episodes
            .iter()
            .chain(self.patterns.iter().flat_map(|p| p.support.iter()))
        {
            let m = &e.memory;
            if !seen.insert(Key::of(m)) {
                continue;
            }
            let Some(o) = m.observation else {
                continue;
            };
            if o.x != x || o.y != observation.y {
                continue;
            }
            matched.insert(Key::of(m));
            let freshness = 1.0 / (1.0 + tick.saturating_sub(m.created_tick) as f32 * 0.01);
            let context = if m.cue == cue { 1.0 } else { 0.5 };
            let weight = m.salience * freshness * context;
            numerator += m.valence * weight;
            denominator += weight;
        }
        let mut associated = BTreeSet::new();
        for edge in &self.edges {
            if matched.contains(&edge.from) && !matched.contains(&edge.to) {
                associated.insert(edge.to);
            }
            if matched.contains(&edge.to) && !matched.contains(&edge.from) {
                associated.insert(edge.from);
            }
        }
        for e in self
            .episodes
            .iter()
            .chain(self.patterns.iter().flat_map(|p| p.support.iter()))
        {
            let key = Key::of(&e.memory);
            if !associated.remove(&key) {
                continue;
            }
            let weight = 0.25 * e.memory.salience
                / (1.0 + tick.saturating_sub(e.memory.created_tick) as f32 * 0.01);
            numerator += e.memory.valence * weight;
            denominator += weight;
        }
        if denominator == 0.0 {
            0.0
        } else {
            (numerator / (1.0 + denominator)).clamp(-2.0, 2.0)
        }
    }
    pub fn validate(
        &self,
        owner: u64,
        budget: Budget,
        width: u16,
        height: u16,
        tick: u64,
    ) -> Result<()> {
        budget.validate()?;
        ensure!(
            self.episodes.len() <= budget.episodes
                && self.working.len() <= budget.working
                && self.patterns.len() <= budget.patterns
                && self.edges.len() <= budget.edges
                && self.non_waking.len() <= 16,
            "cognitive memory budget exceeded"
        );
        let mut unique = BTreeSet::new();
        for e in &self.episodes {
            ensure!(
                unique.insert(Key::of(&e.memory)),
                "duplicate cognitive episode"
            );
        }
        for e in self
            .episodes
            .iter()
            .chain(self.patterns.iter().flat_map(|p| p.support.iter()))
        {
            let m = &e.memory;
            ensure!(
                m.created_tick <= tick
                    && m.action < 5
                    && (0.0..=1.0).contains(&m.salience)
                    && (-2.0..=2.0).contains(&m.valence),
                "invalid cognitive observation"
            );
            ensure!(
                (e.origin == Origin::Personal) == (m.source_id == owner),
                "incorrect source classification"
            );
            if let Some(o) = m.observation {
                ensure!(
                    o.x < width
                        && o.y < height
                        && (0.0..=1.0).contains(&o.food)
                        && (0.0..=0.2).contains(&o.hazard),
                    "invalid cognitive spatial observation"
                );
            }
        }
        let mut contexts = BTreeSet::new();
        for p in &self.patterns {
            ensure!(
                p.x < width
                    && p.y < height
                    && !p.support.is_empty()
                    && p.support.len() <= 4
                    && contexts.insert((p.x, p.y, p.cue.symbol_code())),
                "invalid consolidated pattern"
            );
            let mut keys = BTreeSet::new();
            for e in &p.support {
                ensure!(
                    e.memory.cue == p.cue
                        && e.memory
                            .observation
                            .is_some_and(|o| o.x == p.x && o.y == p.y)
                        && keys.insert(Key::of(&e.memory)),
                    "pattern support provenance differs"
                );
            }
        }
        let keys = self.keys();
        ensure!(
            self.working.iter().all(|k| keys.contains(k))
                && self
                    .edges
                    .iter()
                    .all(|e| e.from != e.to && keys.contains(&e.from) && keys.contains(&e.to)),
            "dangling cognitive reference"
        );
        for e in &self.non_waking {
            match e {
                NonWakingEvidence::Inference {
                    parents,
                    predicted_utility,
                } => ensure!(
                    parents.len() <= 8
                        && parents.iter().all(|k| keys.contains(k))
                        && predicted_utility.is_finite(),
                    "invalid inferred evidence"
                ),
                NonWakingEvidence::Synthetic {
                    tick: t,
                    predicted_utility,
                    ..
                } => ensure!(
                    *t <= tick && predicted_utility.is_finite(),
                    "invalid synthetic evidence"
                ),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn memory(id: u64, tick: u64, cue: Cue, valence: f32) -> Memory {
        Memory {
            id,
            source_id: 1,
            cue,
            action: 2,
            valence,
            salience: 1.0,
            created_tick: tick,
            observation: Some(WakingObservation {
                x: 2,
                y: 3,
                food: 0.8,
                hazard: 0.15,
            }),
            symbol: cue.symbol_code(),
        }
    }
    #[test]
    fn actual_spatial_threat_and_resource_sequences_remain_bounded_and_provenanced() {
        let b = Budget {
            episodes: 2,
            working: 2,
            patterns: 2,
            edges: 3,
        };
        let mut s = Store::default();
        s.observe(1, memory(1, 0, Cue::Resource, 1.0), b);
        s.observe(1, memory(2, 1, Cue::Threat, -1.0), b);
        assert!(s.edges.iter().any(|e| e.relation == Relation::Spatial));
        assert!(s.edges.iter().any(|e| e.relation == Relation::Temporal));
        let q = WakingObservation {
            x: 2,
            y: 3,
            food: 0.8,
            hazard: 0.15,
        };
        assert!(s.retrieve(q, 1, false, 48) < 0.0);
        assert_eq!(s.retrieve(q, 1, true, 48), 0.0);
        s.non_waking.push_back(NonWakingEvidence::Synthetic {
            scene_id: 9,
            tick: 1,
            predicted_utility: 100.0,
        });
        assert!(s.retrieve(q, 1, false, 48) < 0.0);
        for i in 3..100 {
            s.observe(1, memory(i, i, Cue::Resource, 1.0), b);
        }
        s.validate(1, b, 48, 48, 100).unwrap();
        assert_eq!(s.episodes.len(), 2);
        assert!(s.patterns.iter().all(|p| p.support.len() <= 4));
        s.edges.push_back(Edge {
            from: Key { source: 9, id: 9 },
            to: Key { source: 9, id: 10 },
            relation: Relation::Temporal,
        });
        assert!(s.validate(1, b, 48, 48, 100).is_err());
    }
}

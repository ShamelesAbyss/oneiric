use crate::model::{FACTORIAL_ARMS, RunConfig, Treatment};
use crate::sim::Simulation;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::time::Instant;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    pub population_final: usize,
    pub survival_fraction: f32,
    pub mean_energy_survivors: f32,
    pub food_per_initial_agent: f32,
    pub threat_events_per_initial_agent: f32,
    pub behavioral_diversity: usize,
    pub mean_memory_count_survivors: f32,
    pub dream_sessions: u64,
    pub dream_nodes: u64,
    pub recursive_nodes: u64,
    pub transferred_memories: u64,
    #[serde(default)]
    pub shared_dream_sessions: u64,
    #[serde(default)]
    pub shared_dream_participants: u64,
    #[serde(default)]
    pub shared_dream_fragments: u64,
    pub recurring_symbol_types: usize,
    /// Deterministic operation proxy; wall-clock timings are separately marked as noisy.
    pub deterministic_work_units: u64,
    /// Measured runtime for profiling only; do not interpret as a biological effect.
    pub runtime_micros: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArmResult {
    pub treatment: Treatment,
    pub code: String,
    pub outcome: Outcome,
    pub telemetry: Vec<crate::model::TelemetryPoint>,
    pub final_state: Simulation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReplicateResult {
    pub replicate: u32,
    pub seed: u64,
    pub arms: Vec<ArmResult>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExperimentArchive {
    pub schema_version: u32,
    pub model_version: String,
    pub rng_version: String,
    pub config: RunConfig,
    pub replicates: Vec<ReplicateResult>,
    pub scientific_note: String,
}

pub fn run_factorial(mut config: RunConfig, replicates: u32) -> anyhow::Result<ExperimentArchive> {
    config.validate()?;
    anyhow::ensure!(
        replicates > 0 && replicates <= 10_000,
        "replicates must be between 1 and 10000"
    );
    let base_seed = config.seed;
    let mut all = Vec::with_capacity(replicates as usize);
    for replicate in 0..replicates {
        config.seed =
            base_seed.wrapping_add((replicate as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let mut arms = Vec::with_capacity(FACTORIAL_ARMS.len());
        for treatment in FACTORIAL_ARMS {
            let started = Instant::now();
            let mut sim = Simulation::new(config.clone(), treatment)?;
            for _ in 0..config.ticks {
                sim.step();
            }
            let runtime_micros = started.elapsed().as_micros();
            let outcome = summarize(&sim, runtime_micros);
            arms.push(ArmResult {
                treatment,
                code: treatment.code().to_owned(),
                outcome,
                telemetry: sim.telemetry.clone(),
                final_state: sim,
            });
        }
        all.push(ReplicateResult {
            replicate,
            seed: config.seed,
            arms,
        });
    }
    config.seed = base_seed;
    Ok(ExperimentArchive { schema_version: 1, model_version: crate::MODEL_VERSION.to_owned(),
        rng_version: crate::RNG_VERSION.to_owned(), config, replicates: all,
        scientific_note: "Outcomes describe this programmed simulation only. No empirical or consciousness claim is implied.".to_owned() })
}

pub fn summarize(sim: &Simulation, runtime_micros: u128) -> Outcome {
    let n = sim.initial_population.max(1) as f32;
    let survivors = sim.population.len() as f32;
    let founder_survivors = sim
        .population
        .iter()
        .filter(|o| o.parent_id.is_none())
        .count() as f32;
    let mean_energy = if survivors == 0.0 {
        0.0
    } else {
        sim.population.iter().map(|o| o.energy).sum::<f32>() / survivors
    };
    let mean_memories = if survivors == 0.0 {
        0.0
    } else {
        sim.population
            .iter()
            .map(|o| o.memories.len() as f32)
            .sum::<f32>()
            / survivors
    };
    let diversity: BTreeSet<(u8, u8, u8, u8)> = sim
        .population
        .iter()
        .map(|o| {
            (
                (o.genome.exploration * 10.0) as u8,
                (o.genome.risk_sensitivity * 10.0) as u8,
                (o.genome.sociality * 10.0) as u8,
                (o.genome.learning_rate * 10.0) as u8,
            )
        })
        .collect();
    let recurring = sim
        .stats
        .symbol_counts
        .values()
        .filter(|&&count| count >= 3)
        .count();
    let work = sim
        .tick
        .saturating_mul(sim.initial_population as u64)
        .saturating_add(sim.stats.dream_nodes)
        .saturating_add(sim.stats.exchange_copies)
        .saturating_add(sim.stats.shared_dream_fragments);
    Outcome {
        population_final: sim.population.len(),
        survival_fraction: founder_survivors / n,
        mean_energy_survivors: mean_energy,
        food_per_initial_agent: sim.stats.food_units as f32 / n,
        threat_events_per_initial_agent: sim.stats.threat_events as f32 / n,
        behavioral_diversity: diversity.len(),
        mean_memory_count_survivors: mean_memories,
        dream_sessions: sim.stats.dream_sessions,
        dream_nodes: sim.stats.dream_nodes,
        recursive_nodes: sim.stats.recursive_nodes,
        transferred_memories: sim.stats.exchange_copies,
        shared_dream_sessions: sim.stats.shared_dream_sessions,
        shared_dream_participants: sim.stats.shared_dream_participants,
        shared_dream_fragments: sim.stats.shared_dream_fragments,
        recurring_symbol_types: recurring,
        deterministic_work_units: work,
        runtime_micros,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FACTORIAL_ARMS;

    #[test]
    fn factorial_has_all_sixteen_unique_mechanism_combinations() {
        let unique: BTreeSet<_> = FACTORIAL_ARMS
            .iter()
            .map(|a| (a.dreams, a.exchange, a.learning, a.shared_dreams))
            .collect();
        assert_eq!(unique.len(), 16);
    }

    #[test]
    fn deterministic_experiment_outcomes_exclude_noisy_timing() {
        let cfg = RunConfig {
            seed: 91,
            ticks: 25,
            population: 12,
            world_width: 16,
            world_height: 16,
            ..Default::default()
        };
        let a = run_factorial(cfg.clone(), 1).unwrap();
        let b = run_factorial(cfg, 1).unwrap();
        for (aa, bb) in a.replicates[0].arms.iter().zip(&b.replicates[0].arms) {
            assert_eq!(aa.code, bb.code);
            assert_eq!(aa.outcome.population_final, bb.outcome.population_final);
            assert_eq!(aa.outcome.dream_nodes, bb.outcome.dream_nodes);
            assert_eq!(
                aa.final_state
                    .population
                    .iter()
                    .map(|o| (o.id, o.x, o.y, o.energy))
                    .collect::<Vec<_>>(),
                bb.final_state
                    .population
                    .iter()
                    .map(|o| (o.id, o.x, o.y, o.energy))
                    .collect::<Vec<_>>()
            );
        }
    }
}

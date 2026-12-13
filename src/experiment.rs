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
    pub genome_trait_bins: usize,
    /// Between-organism divergence of observed waking action distributions among survivors.
    /// Excludes newborns with no observations; None when fewer than two survive with observations.
    pub survivor_waking_action_divergence: Option<f64>,
    pub survivors_with_waking_actions: usize,
    pub extinction_tick: Option<u64>,
    pub omitted_lineage_records: u64,
    pub mean_memory_count_survivors: f32,
    pub dream_sessions: u64,
    pub dream_nodes: u64,
    pub recursive_nodes: u64,
    pub executable_scenes: u64,
    pub executable_steps: u64,
    pub scene_consolidations: u64,
    pub transferred_memories: u64,
    #[serde(default)]
    pub shared_dream_sessions: u64,
    #[serde(default)]
    pub shared_dream_participants: u64,
    #[serde(default)]
    pub shared_dream_fragments: u64,
    pub collective_scenes: u64,
    pub collective_steps: u64,
    pub collective_contested_cells: u64,
    pub collective_trace_transfers: u64,
    pub collective_consolidations: u64,
    pub nested_trials: u64,
    pub nested_layers: u64,
    pub nested_decisions: u64,
    pub nested_consolidations: u64,
    pub recurring_symbol_types: usize,
    /// Deterministic operation proxy; wall-clock timings are separately marked as noisy.
    pub deterministic_work_units: u64,
    /// Measured runtime for profiling only; do not interpret as a biological effect.
    pub runtime_micros: u128,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArmResult {
    pub treatment: Treatment,
    pub active_mechanisms: crate::model::ActiveMechanisms,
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

const MAX_WORK: u128 = 8_000_000_000;
const MAX_RETAINED_ESTIMATE: u128 = 512 * 1024 * 1024;

/// Conservative admission model for this engine revision, not a time/RSS benchmark.
/// Only count mechanisms enabled in the specific arm. u128 keeps products exact.
fn admit_factorial(config: &RunConfig, replicates: u32) -> anyhow::Result<()> {
    config.validate()?;
    anyhow::ensure!(replicates > 0, "at least one replicate is required");
    let pop = (config.population * 4) as u128;
    let cells = config.world_width as u128 * config.world_height as u128;
    let memory = config.memory_capacity as u128;
    let ticks = config.ticks as u128;
    let dream_intervals = ticks / config.dream_interval.max(1) as u128;
    let exchange_intervals = ticks / config.exchange_interval.max(1) as u128;
    let solo_per_agent = memory
        .min(config.recursion_depth as u128 + 1)
        .min(config.dream_node_budget as u128);
    let mut work = 0;
    let mut retained = 0;
    for arm in FACTORIAL_ARMS {
        let a = arm.active();
        work += ticks * (cells + pop * (5 + memory * (1 + u128::from(a.trace_recall) * 5)));
        if a.waking_exchange {
            work += exchange_intervals * pop * pop;
        }
        // Logical byte estimate includes duplicated top-level telemetry and allocation slack.
        retained += cells * 8
            + pop * (256 + 128 * memory * u128::from(a.trace_storage))
            + (1 + ticks).min(crate::sim::TELEMETRY_LIMIT as u128) * 256
            + (config.population as u128 + pop * (ticks / 30))
                .min(crate::sim::LINEAGE_LIMIT as u128)
                * 96;
        if a.solo_replay && config.dream_mode == crate::counterfactual::DreamMode::Replay {
            work += dream_intervals * pop * solo_per_agent * (1 + memory * 2);
            retained +=
                (dream_intervals * pop * solo_per_agent).min(crate::sim::TRACE_LIMIT as u128) * 128;
        }
        if a.solo_replay && config.dream_mode != crate::counterfactual::DreamMode::Replay {
            work += dream_intervals * pop * (memory + 1024);
            retained += (dream_intervals * pop).min(crate::counterfactual::RETAINED_SCENES as u128)
                * crate::counterfactual::WORST_RETAINED_BYTES;
        }
        if a.solo_replay && config.nest_mode != crate::nested::NestMode::Off {
            let layers = crate::nested::layer_count(config.nest_budget, config.nest_depth) as u128;
            work += dream_intervals * pop * layers * 512;
            retained += (dream_intervals * pop).min(crate::nested::HISTORY_LIMIT as u128)
                * crate::nested::RETAINED_BYTES;
        }
        if a.shared_scene {
            work += dream_intervals * (cells + pop * 512);
            retained += (dream_intervals * (pop / 2)).min(crate::sim::SHARED_LIMIT as u128) * 1_024;
            if config.shared_mode != crate::collective::SharedMode::Replay {
                work += dream_intervals * pop * (1024 + memory * 16);
                retained += (dream_intervals * (pop / 2))
                    .min(crate::collective::HISTORY_LIMIT as u128)
                    * crate::collective::RETAINED_BYTES;
            }
        }
    }
    anyhow::ensure!(
        work * replicates as u128 <= MAX_WORK,
        "factorial work budget exceeded; reduce ticks, replicates, population or habitat size"
    );
    anyhow::ensure!(
        retained * replicates as u128 <= MAX_RETAINED_ESTIMATE,
        "factorial retained-state budget exceeded; reduce ticks, replicates or population"
    );
    Ok(())
}

pub fn run_factorial(mut config: RunConfig, replicates: u32) -> anyhow::Result<ExperimentArchive> {
    admit_factorial(&config, replicates)?;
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
                active_mechanisms: treatment.active(),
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
    Ok(ExperimentArchive { schema_version: 8, model_version: crate::MODEL_VERSION.to_owned(),
        rng_version: crate::RNG_VERSION.to_owned(), config, replicates: all,
        scientific_note: "Outcomes describe this programmed simulation only. No empirical or consciousness claim is implied.".to_owned() })
}

/// Generalized Jensen–Shannon divergence normalized by the five-action log ceiling.
/// Every observed survivor has equal weight, independently of age.
fn waking_action_divergence(pop: &[crate::model::Organism]) -> (Option<f64>, usize) {
    use crate::model::ACTION_COUNT;
    fn entropy(p: &[f64]) -> f64 {
        -p.iter()
            .filter(|&&x| x > 0.0)
            .map(|&x| x * x.ln())
            .sum::<f64>()
    }
    let mut count = 0;
    let mut entropy_sum = 0.0;
    let mut mean = [0.0; ACTION_COUNT];
    for organism in pop {
        let counts = organism.waking_action_counts;
        let total: u64 = counts.iter().map(|&n| u64::from(n)).sum();
        if total == 0 {
            continue;
        }
        let frequencies = counts.map(|n| f64::from(n) / total as f64);
        for (sum, probability) in mean.iter_mut().zip(frequencies) {
            *sum += probability;
        }
        entropy_sum += entropy(&frequencies);
        count += 1;
    }
    if count < 2 {
        return (None, count);
    }
    for probability in &mut mean {
        *probability /= count as f64;
    }
    let value = ((entropy(&mean) - entropy_sum / count as f64) / (ACTION_COUNT as f64).ln())
        .clamp(0.0, 1.0);
    (Some(value), count)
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
        .saturating_add(sim.stats.executable_steps)
        .saturating_add(sim.stats.collective_steps)
        .saturating_add(sim.stats.nested_decisions)
        .saturating_add(sim.stats.exchange_copies)
        .saturating_add(sim.stats.shared_dream_fragments);
    let (survivor_waking_action_divergence, survivors_with_waking_actions) =
        waking_action_divergence(&sim.population);
    Outcome {
        population_final: sim.population.len(),
        survival_fraction: founder_survivors / n,
        mean_energy_survivors: mean_energy,
        food_per_initial_agent: sim.stats.food_units as f32 / n,
        threat_events_per_initial_agent: sim.stats.threat_events as f32 / n,
        genome_trait_bins: diversity.len(),
        survivor_waking_action_divergence,
        survivors_with_waking_actions,
        extinction_tick: sim.stats.extinction_tick,
        omitted_lineage_records: sim.omitted_lineage_records(),
        mean_memory_count_survivors: mean_memories,
        dream_sessions: sim.stats.dream_sessions,
        dream_nodes: sim.stats.dream_nodes,
        recursive_nodes: sim.stats.recursive_nodes,
        executable_scenes: sim.stats.executable_scenes,
        executable_steps: sim.stats.executable_steps,
        scene_consolidations: sim.stats.scene_consolidations,
        transferred_memories: sim.stats.exchange_copies,
        shared_dream_sessions: sim.stats.shared_dream_sessions,
        shared_dream_participants: sim.stats.shared_dream_participants,
        shared_dream_fragments: sim.stats.shared_dream_fragments,
        collective_scenes: sim.stats.collective_scenes,
        collective_steps: sim.stats.collective_steps,
        collective_contested_cells: sim.stats.collective_contested_cells,
        collective_trace_transfers: sim.stats.collective_trace_transfers,
        collective_consolidations: sim.stats.collective_consolidations,
        nested_trials: sim.stats.nested_trials,
        nested_layers: sim.stats.nested_layers,
        nested_decisions: sim.stats.nested_decisions,
        nested_consolidations: sim.stats.nested_consolidations,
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
    fn observed_action_divergence_distinguishes_identical_and_separated_policies() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 3,
                ..Default::default()
            },
            FACTORIAL_ARMS[0],
        )
        .unwrap();
        assert_eq!(waking_action_divergence(&sim.population), (None, 0));
        sim.population[0].waking_action_counts = [10, 0, 0, 0, 0];
        assert_eq!(waking_action_divergence(&sim.population), (None, 1));
        sim.population[1].waking_action_counts = [80, 0, 0, 0, 0];
        assert_eq!(waking_action_divergence(&sim.population), (Some(0.0), 2));
        sim.population[1].waking_action_counts = [0, 80, 0, 0, 0];
        let (divergence, n) = waking_action_divergence(&sim.population);
        assert_eq!(n, 2);
        assert!((divergence.unwrap() - 2.0_f64.ln() / 5.0_f64.ln()).abs() < 1e-12);

        let mut live = Simulation::new(
            RunConfig {
                population: 12,
                ..Default::default()
            },
            FACTORIAL_ARMS[0],
        )
        .unwrap();
        for _ in 0..5 {
            live.step();
        }
        live.validate().unwrap();
        assert!(
            live.population
                .iter()
                .all(|o| o.waking_action_counts.iter().sum::<u32>() == o.age)
        );
        assert!(
            summarize(&live, 0)
                .survivor_waking_action_divergence
                .is_some()
        );
    }

    #[test]
    fn factorial_limits_apply_to_the_whole_campaign_before_startup() {
        let default = RunConfig::default();
        admit_factorial(&default, 1).unwrap();
        assert!(admit_factorial(&default, u32::MAX).is_err());
        let trivial = RunConfig {
            ticks: 0,
            ..default.clone()
        };
        assert!(
            admit_factorial(&trivial, u32::MAX)
                .unwrap_err()
                .to_string()
                .contains("retained-state budget")
        );
        let expensive = RunConfig {
            ticks: 10_000_000,
            ..default
        };
        assert!(
            admit_factorial(&expensive, 1)
                .unwrap_err()
                .to_string()
                .contains("work budget")
        );
    }

    #[test]
    fn nominal_arms_have_fourteen_distinct_activation_profiles() {
        let profiles: BTreeSet<_> = FACTORIAL_ARMS.iter().map(|t| t.active()).collect();
        assert_eq!(profiles.len(), 14);
        for t in FACTORIAL_ARMS {
            let a = t.active();
            assert_eq!(a.reward_learning, t.learning);
            assert_eq!(a.trace_recall, t.learning && t.trace_storage);
            if !t.trace_storage {
                assert!(!a.waking_exchange && !a.solo_replay && !a.solo_replay_updates);
                assert!(!a.shared_scene && !a.shared_scene_updates);
            }
            if !t.learning {
                assert!(!a.solo_replay_updates && !a.shared_scene_updates);
            }
        }
    }

    #[test]
    fn factorial_has_all_thirty_two_unique_mechanism_combinations() {
        let unique: BTreeSet<_> = FACTORIAL_ARMS
            .iter()
            .map(|a| {
                (
                    a.dreams,
                    a.exchange,
                    a.learning,
                    a.shared_dreams,
                    a.trace_storage,
                )
            })
            .collect();
        assert_eq!(FACTORIAL_ARMS.len(), 32);
        assert_eq!(unique.len(), 32);
        assert!(FACTORIAL_ARMS[..16].iter().all(|arm| arm.trace_storage));
        assert!(FACTORIAL_ARMS[16..].iter().all(|arm| !arm.trace_storage));
        for index in 0..16 {
            let with_storage = FACTORIAL_ARMS[index];
            let without_storage = FACTORIAL_ARMS[index + 16];
            assert_eq!(with_storage.dreams, without_storage.dreams);
            assert_eq!(with_storage.exchange, without_storage.exchange);
            assert_eq!(with_storage.learning, without_storage.learning);
            assert_eq!(with_storage.shared_dreams, without_storage.shared_dreams);
            assert_ne!(with_storage.code(), without_storage.code());
        }
    }

    #[test]
    fn original_treatment_codes_and_clean_memory_contrast_are_stable() {
        let codes = FACTORIAL_ARMS[..16]
            .iter()
            .map(|arm| arm.code())
            .collect::<Vec<_>>();
        assert_eq!(
            codes,
            vec![
                "awake-isolated-no-learning",
                "awake-isolated-learning",
                "awake-exchange-no-learning",
                "awake-exchange-learning",
                "dream-isolated-no-learning",
                "dream-isolated-learning",
                "dream-exchange-no-learning",
                "dream-exchange-learning",
                "awake-isolated-no-learning-shared-dream",
                "awake-isolated-learning-shared-dream",
                "awake-exchange-no-learning-shared-dream",
                "awake-exchange-learning-shared-dream",
                "dream-isolated-no-learning-shared-dream",
                "dream-isolated-learning-shared-dream",
                "dream-exchange-no-learning-shared-dream",
                "dream-exchange-learning-shared-dream",
            ]
        );
        assert_eq!(
            FACTORIAL_ARMS[16].code(),
            "awake-isolated-no-learning-no-trace-memory"
        );
        let no_trace_no_learning = FACTORIAL_ARMS[16];
        let stored_unretrieved = FACTORIAL_ARMS[0];
        let stored_and_learning = FACTORIAL_ARMS[1];
        assert!(!no_trace_no_learning.trace_storage && !no_trace_no_learning.learning);
        assert!(stored_unretrieved.trace_storage && !stored_unretrieved.learning);
        assert!(stored_and_learning.trace_storage && stored_and_learning.learning);
        for arm in [
            no_trace_no_learning,
            stored_unretrieved,
            stored_and_learning,
        ] {
            assert!(!arm.dreams && !arm.exchange && !arm.shared_dreams);
        }
    }

    #[test]
    fn legacy_treatment_json_defaults_trace_storage_to_enabled() {
        let treatment: Treatment = serde_json::from_value(serde_json::json!({
            "dreams": false,
            "exchange": false,
            "learning": false
        }))
        .unwrap();
        assert!(treatment.trace_storage);
        assert_eq!(treatment.code(), "awake-isolated-no-learning");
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
        assert_eq!(a.schema_version, 8);
        assert_eq!(a.replicates[0].arms.len(), 32);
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

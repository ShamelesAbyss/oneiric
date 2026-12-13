//! Controlled architecture study with paired seed-level inference and independently held-out terrain.
use crate::{
    counterfactual::{self, DreamMode, HORIZON, SIDE, Tile},
    model::{FACTORIAL_ARMS, Organism, RunConfig},
    nested::{self, NestMode},
    rng::{DetRng, keyed_seed},
    sim::Simulation,
    world::World,
};
use serde::{Deserialize, Serialize};

const ARMS: [Arm; 5] = [
    Arm::Neutral,
    Arm::FlatFrozen,
    Arm::FlatPlastic,
    Arm::RecursiveFrozen,
    Arm::RecursivePlastic,
];
const TRAIN_INTERVAL: u64 = 12;
const TEST_HORIZON: usize = 8;
const HELDOUT_NAMES: [&str; 3] = ["unseen baseline", "crosswind hazard", "offset food shoal"];
const HELDOUT_CASES: usize = HELDOUT_NAMES.len();
const BOOTSTRAPS: usize = 2_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arm {
    Neutral,
    FlatFrozen,
    FlatPlastic,
    RecursiveFrozen,
    RecursivePlastic,
}

impl Arm {
    fn plastic(self) -> bool {
        matches!(self, Self::FlatPlastic | Self::RecursivePlastic)
    }
    fn nesting(self) -> NestMode {
        match self {
            Self::RecursiveFrozen | Self::RecursivePlastic => NestMode::Recursive,
            _ => NestMode::FlatControl,
        }
    }
    fn dream(self) -> DreamMode {
        if self == Self::Neutral {
            DreamMode::Neutral
        } else {
            DreamMode::Counterfactual
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct StudyConfig {
    pub seed: u64,
    pub replicates: u8,
    pub founders: usize,
    pub training_ticks: u64,
    pub nested_budget: u8,
    pub nested_depth: u8,
}

impl Default for StudyConfig {
    fn default() -> Self {
        Self {
            seed: 44_041,
            replicates: 12,
            founders: 16,
            training_ticks: 96,
            nested_budget: 24,
            nested_depth: 3,
        }
    }
}

impl StudyConfig {
    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (4..=32).contains(&self.replicates),
            "study requires 4–32 independent seed blocks"
        );
        anyhow::ensure!(
            (4..=32).contains(&self.founders),
            "study requires 4–32 founders per block"
        );
        anyhow::ensure!(
            (24..=384).contains(&self.training_ticks),
            "training span must be 24–384 ticks"
        );
        RunConfig {
            dream_mode: DreamMode::Counterfactual,
            nest_mode: NestMode::Recursive,
            nest_budget: self.nested_budget,
            nest_depth: self.nested_depth,
            ..Default::default()
        }
        .validate()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Probe {
    pub heldout_seed: u64,
    pub scenario: String,
    pub first_action: u8,
    pub utility: f32,
    pub harvested: f32,
    pub hazard_cost: f32,
    pub actions: [u8; 5],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Specimen {
    pub founder: u64,
    pub training_exposures: u32,
    pub matched_training_decisions: u32,
    pub training_updates: u32,
    pub learned_preferences: [f32; 5],
    pub probes: Vec<Probe>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Condition {
    pub arm: Arm,
    pub mean_heldout_utility: f64,
    pub specimens: Vec<Specimen>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SeedBlock {
    pub training_seed: u64,
    pub heldout_seeds: [u64; HELDOUT_CASES],
    pub waking_founders_alive_after_training: usize,
    pub conditions: Vec<Condition>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Contrast {
    pub name: String,
    pub treatment: Arm,
    pub reference: Arm,
    pub mean_difference: f64,
    /// Sample-SD standardized paired effect. Undefined at zero dispersion.
    pub paired_dz: Option<f64>,
    pub percentile_bootstrap_95: [f64; 2],
    pub by_seed: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Archive {
    pub schema_version: u32,
    pub model_version: String,
    pub rng_version: String,
    pub config: StudyConfig,
    pub blocks: Vec<SeedBlock>,
    pub contrasts: Vec<Contrast>,
    pub qualification: String,
}

#[derive(Clone, Copy, Default)]
struct Learner {
    values: [f32; 5],
    exposures: u32,
    decisions: u32,
    updates: u32,
}

fn scenario(seed: u64, variant: usize) -> anyhow::Result<(&'static str, [Tile; SIDE * SIDE])> {
    let w = World::new(SIDE as u16, SIDE as u16, seed)?;
    let name = HELDOUT_NAMES[variant];
    let tiles = std::array::from_fn(|i| {
        let col = i % SIDE;
        let row = i / SIDE;
        let (food, hazard) = match variant {
            1 => (
                w.food[i] * 0.75,
                (w.hazard[i] + if col == 2 || row == 1 { 0.25 } else { 0.0 }).min(1.0),
            ),
            2 => (
                if col >= 4 && row <= 4 {
                    w.food[i]
                } else {
                    w.food[i] * 0.18
                },
                w.hazard[i],
            ),
            _ => (w.food[i], w.hazard[i]),
        };
        Tile {
            food,
            hazard,
            food_source: None,
            hazard_source: None,
        }
    });
    Ok((name, tiles))
}

fn heldout(org: &Organism, seed: u64, name: &str, tiles: [Tile; SIDE * SIDE]) -> Probe {
    let score = |a: u8| {
        let tile = tiles[counterfactual::destination((SIDE * SIDE) / 2, a)];
        tile.food.min(0.20) * 3.0 - tile.hazard * (1.4 + org.genome.risk_sensitivity)
            + org.q_values[a as usize] * 0.35
            - if a == 0 { 0.0 } else { 0.02 }
    };
    let first_action = (0..5)
        .max_by(|&a, &b| score(a).total_cmp(&score(b)).then_with(|| b.cmp(&a)))
        .unwrap_or(0);
    let r = counterfactual::rollout_n(tiles, org, first_action, seed, TEST_HORIZON);
    let mut actions = [0; 5];
    for m in &r.transitions {
        actions[m.action as usize] += 1;
    }
    Probe {
        heldout_seed: seed,
        scenario: name.to_string(),
        first_action,
        utility: r.utility,
        harvested: r.transitions.iter().map(|m| m.food_harvested).sum(),
        hazard_cost: r.transitions.iter().map(|m| m.hazard_cost).sum(),
        actions,
    }
}

fn block(
    training_seed: u64,
    heldout_seeds: [u64; HELDOUT_CASES],
    cfg: &StudyConfig,
) -> anyhow::Result<SeedBlock> {
    let cfg0 = RunConfig {
        seed: training_seed,
        population: cfg.founders,
        world_width: 24,
        world_height: 24,
        nest_depth: cfg.nested_depth,
        nest_budget: cfg.nested_budget,
        ..Default::default()
    };
    // Reference environment does not adapt to experimental policies. This is
    // a common recorded exposure stream, not online training in five ecosystems.
    let mut reference = Simulation::new(cfg0.clone(), FACTORIAL_ARMS[0])?;
    let original = reference.population.clone();
    let mut learners = vec![[Learner::default(); ARMS.len()]; cfg.founders];
    for _ in 0..cfg.training_ticks {
        reference.step();
        if !reference.tick.is_multiple_of(TRAIN_INTERVAL) {
            continue;
        }
        for org in reference
            .population
            .iter()
            .filter(|o| o.parent_id.is_none())
        {
            let metrics = &mut learners[org.id as usize];
            for (i, arm) in ARMS.into_iter().enumerate() {
                let study_config = RunConfig {
                    dream_mode: arm.dream(),
                    nest_mode: arm.nesting(),
                    ..cfg0.clone()
                };
                let mut specimen = org.clone();
                specimen.q_values = metrics[i].values;
                if let Some(root) = counterfactual::execute(
                    &mut specimen,
                    &reference.world,
                    reference.tick,
                    &study_config,
                    false,
                ) && let Some(trial) = nested::execute(
                    &root,
                    &mut specimen,
                    &study_config,
                    &reference.world,
                    arm.plastic(),
                ) {
                    metrics[i].values = specimen.q_values;
                    metrics[i].exposures += 1;
                    metrics[i].decisions += (2 * HORIZON) as u32 + u32::from(trial.decisions);
                    metrics[i].updates += u32::from(trial.applied_delta > 0.0);
                }
            }
            debug_assert!(
                metrics
                    .windows(2)
                    .all(|w| w[0].exposures == w[1].exposures && w[0].decisions == w[1].decisions)
            );
        }
    }
    let heldout_fields: Vec<_> = heldout_seeds
        .iter()
        .enumerate()
        .map(|(i, &seed)| scenario(seed, i))
        .collect::<anyhow::Result<_>>()?;
    let mut conditions = Vec::with_capacity(ARMS.len());
    for (i, arm) in ARMS.into_iter().enumerate() {
        let mut specimens = Vec::with_capacity(cfg.founders);
        for founder in &original {
            let stats = learners[founder.id as usize][i];
            let mut specimen = founder.clone();
            specimen.q_values = stats.values;
            let probes: Vec<_> = heldout_seeds
                .iter()
                .zip(&heldout_fields)
                .map(|(&seed, &(name, tiles))| heldout(&specimen, seed, name, tiles))
                .collect();
            specimens.push(Specimen {
                founder: founder.id,
                training_exposures: stats.exposures,
                matched_training_decisions: stats.decisions,
                training_updates: stats.updates,
                learned_preferences: stats.values,
                probes,
            });
        }
        let mean_heldout_utility = specimens
            .iter()
            .flat_map(|s| &s.probes)
            .map(|p| f64::from(p.utility))
            .sum::<f64>()
            / (specimens.len() * HELDOUT_CASES) as f64;
        conditions.push(Condition {
            arm,
            mean_heldout_utility,
            specimens,
        });
    }
    Ok(SeedBlock {
        training_seed,
        heldout_seeds,
        conditions,
        waking_founders_alive_after_training: reference
            .population
            .iter()
            .filter(|o| o.parent_id.is_none())
            .count(),
    })
}

fn summarize(name: &str, treatment: Arm, reference: Arm, by_seed: Vec<f64>, seed: u64) -> Contrast {
    let n = by_seed.len();
    let mean_difference = by_seed.iter().sum::<f64>() / n as f64;
    let sd = (by_seed
        .iter()
        .map(|v| (v - mean_difference).powi(2))
        .sum::<f64>()
        / (n - 1) as f64)
        .sqrt();
    let paired_dz = (sd > 1e-12).then(|| mean_difference / sd);
    let mut rng = DetRng::new(seed);
    let mut resamples = (0..BOOTSTRAPS)
        .map(|_| (0..n).map(|_| by_seed[rng.index(n)]).sum::<f64>() / n as f64)
        .collect::<Vec<_>>();
    resamples.sort_by(f64::total_cmp);
    Contrast {
        name: name.to_owned(),
        treatment,
        reference,
        mean_difference,
        paired_dz,
        by_seed,
        percentile_bootstrap_95: [resamples[50], resamples[1949]],
    }
}

fn block_seeds(seed: u64, replicate: u64) -> (u64, [u64; HELDOUT_CASES]) {
    // The wrapping odd multiplier is injective across the bounded offsets.
    let seed_at = |ordinal: u64| seed.wrapping_add(ordinal.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let start = replicate * (HELDOUT_CASES as u64 + 1);
    (
        seed_at(start),
        std::array::from_fn(|i| seed_at(start + i as u64 + 1)),
    )
}

fn contrasts_for(seed: u64, blocks: &[SeedBlock]) -> Vec<Contrast> {
    [
        (
            "recursive vs flat, plastic",
            Arm::RecursivePlastic,
            Arm::FlatPlastic,
        ),
        (
            "recursion without plasticity, negative control",
            Arm::RecursiveFrozen,
            Arm::FlatFrozen,
        ),
        (
            "flat plastic vs its frozen control",
            Arm::FlatPlastic,
            Arm::FlatFrozen,
        ),
        (
            "recursive plastic vs its frozen control",
            Arm::RecursivePlastic,
            Arm::RecursiveFrozen,
        ),
        (
            "recursive plastic vs neutral frozen, compound contrast",
            Arm::RecursivePlastic,
            Arm::Neutral,
        ),
    ]
    .iter()
    .enumerate()
    .map(|(i, &(name, tr, co))| {
        let index = |choice: Arm| ARMS.iter().position(|&a| a == choice).unwrap();
        let differences = blocks
            .iter()
            .map(|b| {
                b.conditions[index(tr)].mean_heldout_utility
                    - b.conditions[index(co)].mean_heldout_utility
            })
            .collect();
        summarize(
            name,
            tr,
            co,
            differences,
            keyed_seed(seed, i as u64, 0, 0x0053_5455_4459),
        )
    })
    .collect()
}

pub fn run(config: StudyConfig) -> anyhow::Result<Archive> {
    config.validate()?;
    let mut blocks = Vec::with_capacity(usize::from(config.replicates));
    for replicate in 0..u64::from(config.replicates) {
        let (train, test) = block_seeds(config.seed, replicate);
        blocks.push(block(train, test, &config)?);
    }
    let contrasts = contrasts_for(config.seed, &blocks);
    Ok(Archive {
        schema_version: 1, model_version: crate::MODEL_VERSION.to_owned(), rng_version: crate::RNG_VERSION.to_owned(),
        config, blocks, contrasts,
        qualification: "Exploratory synthetic study. Seed blocks are the inference units. Percentile intervals are unadjusted and do not prove a benefit. No biological or subjective claim.".to_owned(),
    })
}

/// Check evidence structure and derive the published statistics again. This
/// checks internal consistency, not provenance; independent replay is separate.
pub fn audit(archive: &Archive) -> anyhow::Result<()> {
    use anyhow::ensure;
    ensure!(
        archive.schema_version == 1,
        "unsupported study archive schema"
    );
    ensure!(
        archive.model_version == crate::MODEL_VERSION,
        "unsupported study model"
    );
    ensure!(
        archive.rng_version == crate::RNG_VERSION,
        "unsupported study RNG"
    );
    let config = &archive.config;
    config.validate()?;
    ensure!(
        archive.blocks.len() == usize::from(config.replicates),
        "wrong seed block count"
    );
    let near = |a: f64, b: f64| {
        a.is_finite()
            && b.is_finite()
            && (a - b).abs() <= 8.0 * f64::EPSILON * a.abs().max(b.abs()).max(1.0)
    };
    for (i, b) in archive.blocks.iter().enumerate() {
        ensure!(
            (b.training_seed, b.heldout_seeds) == block_seeds(config.seed, i as u64),
            "incorrect training or held-out seed in block {i}"
        );
        ensure!(
            b.waking_founders_alive_after_training <= config.founders,
            "invalid survival count in block {i}"
        );
        ensure!(
            b.conditions.len() == ARMS.len(),
            "wrong arm count in block {i}"
        );
        ensure!(
            b.conditions
                .iter()
                .all(|row| row.specimens.len() == config.founders),
            "wrong founder count in block {i}"
        );
        let matched = &b.conditions[0].specimens;
        for (row, arm) in b.conditions.iter().zip(ARMS) {
            ensure!(row.arm == arm, "incorrect arm order in block {i}");
            for (id, (s, control)) in row.specimens.iter().zip(matched).enumerate() {
                ensure!(
                    s.founder == id as u64 && s.probes.len() == HELDOUT_CASES,
                    "invalid founder or probe count in block {i}, arm {arm:?}"
                );
                ensure!(
                    s.training_exposures == control.training_exposures
                        && u64::from(s.training_exposures)
                            <= config.training_ticks / TRAIN_INTERVAL
                        && s.matched_training_decisions == control.matched_training_decisions
                        && s.training_updates <= s.training_exposures,
                    "unmatched training in block {i}, founder {id}, arm {arm:?}"
                );
                let nested_work = nested::layer_count(config.nested_budget, config.nested_depth)
                    * nested::CHILD_HORIZON;
                let per_exposure = 2 * (HORIZON + nested_work) as u64;
                ensure!(
                    u64::from(s.matched_training_decisions)
                        == u64::from(s.training_exposures) * per_exposure,
                    "wrong fixed training work in block {i}, founder {id}"
                );
                ensure!(
                    s.learned_preferences.iter().all(|q| q.is_finite())
                        && (arm.plastic()
                            || (s.training_updates == 0 && s.learned_preferences == [0.0; 5])),
                    "invalid learned state in block {i}, founder {id}, arm {arm:?}"
                );
                for (k, p) in s.probes.iter().enumerate() {
                    ensure!(
                        p.heldout_seed == b.heldout_seeds[k]
                            && p.scenario == HELDOUT_NAMES[k]
                            && p.utility.is_finite()
                            && p.harvested.is_finite()
                            && p.harvested >= 0.0
                            && p.hazard_cost.is_finite()
                            && p.hazard_cost >= 0.0
                            && p.actions
                                .get(usize::from(p.first_action))
                                .is_some_and(|&n| n > 0)
                            && p.actions.iter().map(|&n| usize::from(n)).sum::<usize>()
                                == TEST_HORIZON,
                        "invalid held-out record in block {i}, founder {id}, arm {arm:?}, probe {k}"
                    );
                }
                if !arm.plastic() {
                    ensure!(
                        s.probes == control.probes,
                        "frozen control changed in block {i}, founder {id}"
                    );
                }
            }
            let mean = row
                .specimens
                .iter()
                .flat_map(|s| &s.probes)
                .map(|p| f64::from(p.utility))
                .sum::<f64>()
                / (config.founders * HELDOUT_CASES) as f64;
            ensure!(
                near(row.mean_heldout_utility, mean),
                "incorrect held-out mean in block {i}, arm {arm:?}"
            );
        }
    }
    let derived = contrasts_for(config.seed, &archive.blocks);
    ensure!(
        archive.contrasts.len() == derived.len(),
        "wrong contrast count"
    );
    for (given, actual) in archive.contrasts.iter().zip(derived) {
        let optional = match (given.paired_dz, actual.paired_dz) {
            (None, None) => true,
            (Some(x), Some(y)) => (x - y).abs() <= 1e-10 * x.abs().max(y.abs()).max(1.0),
            _ => false,
        };
        ensure!(
            given.name == actual.name
                && given.treatment == actual.treatment
                && given.reference == actual.reference
                && near(given.mean_difference, actual.mean_difference)
                && optional
                && given.by_seed.len() == actual.by_seed.len()
                && given
                    .by_seed
                    .iter()
                    .zip(actual.by_seed)
                    .all(|(&x, y)| near(x, y))
                && given
                    .percentile_bootstrap_95
                    .into_iter()
                    .zip(actual.percentile_bootstrap_95)
                    .all(|(x, y)| near(x, y)),
            "incorrect contrast: {}",
            actual.name
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn study_audits_valid_archives_and_rejects_changed_evidence() {
        let original = run(StudyConfig {
            replicates: 4,
            founders: 4,
            training_ticks: 24,
            ..Default::default()
        })
        .unwrap();
        let roundtrip: Archive =
            serde_json::from_slice(&serde_json::to_vec_pretty(&original).unwrap()).unwrap();
        audit(&roundtrip).unwrap();

        let mut changed = roundtrip.clone();
        changed.blocks[0].heldout_seeds[1] = changed.blocks[0].training_seed;
        assert!(audit(&changed).unwrap_err().to_string().contains("seed"));

        let mut changed = roundtrip.clone();
        changed.blocks[0].conditions[1].specimens[0].learned_preferences[0] = 0.25;
        assert!(
            audit(&changed)
                .unwrap_err()
                .to_string()
                .contains("learned state")
        );

        let mut changed = roundtrip.clone();
        changed.blocks[0].conditions[2].specimens[0].matched_training_decisions += 1;
        assert!(
            audit(&changed)
                .unwrap_err()
                .to_string()
                .contains("training")
        );

        let mut changed = roundtrip;
        changed.contrasts[0].percentile_bootstrap_95[1] += 0.001;
        assert!(
            audit(&changed)
                .unwrap_err()
                .to_string()
                .contains("contrast")
        );
    }

    #[test]
    fn effects_operate_on_seed_blocks_and_keep_null_result() {
        let zero = summarize("zero", Arm::FlatFrozen, Arm::Neutral, vec![0.0; 4], 1);
        assert_eq!(zero.mean_difference, 0.0);
        assert_eq!(zero.percentile_bootstrap_95, [0.0, 0.0]);
        assert_eq!(zero.paired_dz, None);
        let hit = summarize(
            "effect",
            Arm::FlatPlastic,
            Arm::FlatFrozen,
            vec![1.0, 2.0, 3.0, 4.0],
            1,
        );
        assert_eq!(hit.mean_difference, 2.5);
        assert!((hit.paired_dz.unwrap() - 2.5 / (5.0_f64 / 3.0).sqrt()).abs() < 1e-12);
        assert!(hit.percentile_bootstrap_95[0] < hit.mean_difference);
        assert!(hit.percentile_bootstrap_95[1] > hit.mean_difference);
    }

    #[test]
    fn study_matches_exposure_work_and_holds_waking_frozen_controls_exact() {
        let config = StudyConfig {
            replicates: 4,
            founders: 4,
            training_ticks: 24,
            ..Default::default()
        };
        let first = rayon::ThreadPoolBuilder::new()
            .num_threads(1)
            .build()
            .unwrap()
            .install(|| run(config.clone()))
            .unwrap();
        let second = rayon::ThreadPoolBuilder::new()
            .num_threads(3)
            .build()
            .unwrap()
            .install(|| run(config))
            .unwrap();
        assert_eq!(
            serde_json::to_vec(&first).unwrap(),
            serde_json::to_vec(&second).unwrap()
        );
        let mut unique = BTreeSet::new();
        for b in &first.blocks {
            assert!(unique.insert(b.training_seed));
            for s in b.heldout_seeds {
                assert!(unique.insert(s));
            }
            for condition in &b.conditions {
                assert_eq!(condition.specimens.len(), 4);
                for (i, a) in condition.specimens.iter().enumerate() {
                    let neutral = &b.conditions[0].specimens[i];
                    assert_eq!(neutral.training_exposures, a.training_exposures);
                    assert_eq!(
                        neutral.matched_training_decisions,
                        a.matched_training_decisions
                    );
                    assert_eq!(a.probes.len(), HELDOUT_CASES);
                    if !condition.arm.plastic() {
                        assert_eq!(a.probes, neutral.probes);
                        assert_eq!(a.training_updates, 0);
                    }
                }
            }
        }
        assert_eq!(unique.len(), 16);
        assert!(first.contrasts[1].by_seed.iter().all(|v| *v == 0.0));
    }
}

//! Prespecified, yoked acquisition and frozen held-out transfer. Seeds, not agents, are replicates.
use crate::{
    model::{FACTORIAL_ARMS, Organism, RunConfig},
    noctilucent::{Brain, Config, Controller, MemoryMode},
    rng::{DetRng, keyed_seed},
    sim::{Simulation, cognitive_action},
    world::World,
};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const PROTOCOL: &str = "noctilucent-foundation-yoked-v1";
const MASTER: u64 = 0x4e4f_4354_494c_0001;
pub const ARMS: [&str; 6] = [
    "legacy-global",
    "hierarchical-global",
    "legacy-contextual",
    "hierarchical-contextual",
    "hierarchical-contextual-frozen",
    "hierarchical-contextual-displaced",
];
pub fn configs() -> [Config; 6] {
    [
        Config {
            memory: MemoryMode::Legacy,
            controller: Controller::Global,
            ..Default::default()
        },
        Config {
            controller: Controller::Global,
            ..Default::default()
        },
        Config {
            memory: MemoryMode::Legacy,
            ..Default::default()
        },
        Config::default(),
        Config {
            plasticity: false,
            ..Default::default()
        },
        Config {
            displaced_retrieval: true,
            ..Default::default()
        },
    ]
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub organism_id: u64,
    pub case: usize,
    pub arena_seed: u64,
    pub decisions: usize,
    pub utility: [f64; 6],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Block {
    pub seed: u64,
    pub utility: [f64; 6],
    pub trained_founders: usize,
    pub evaluation_decisions: u64,
    pub probes: Vec<Probe>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contrast {
    pub name: String,
    pub per_seed: Vec<f64>,
    pub mean: f64,
    pub ci95: [f64; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    pub protocol: String,
    pub model: String,
    pub seed_blocks: u8,
    pub founders: usize,
    pub training_ticks: u64,
    pub heldout_worlds: usize,
    pub decisions_per_founder: usize,
    pub configurations: Vec<Config>,
    pub blocks: Vec<Block>,
    pub contrasts: Vec<Contrast>,
}
fn evaluate(
    org: &Organism,
    brain: &Brain,
    config: &Config,
    seed: u64,
    case: usize,
    training_ticks: u64,
) -> f64 {
    let arena_seed = keyed_seed(seed, case as u64, org.id, 0x4845_4c44);
    let mut world = World::new(48, 48, arena_seed).expect("fixed held-out dimensions");
    let mut agent = org.clone();
    let mut policy = brain.clone();
    // Retained legacy memory is needed by legacy recall; spatial coordinates remain observations
    // of the training world, not claims that the held-out world was previously seen.
    let mut rng = DetRng::new(keyed_seed(arena_seed, 0, org.id, 0x5354_4152));
    agent.x = (rng.next_u64() % 48) as u16;
    agent.y = (rng.next_u64() % 48) as u16;
    let run = RunConfig {
        seed: arena_seed,
        ..Default::default()
    };
    let mut total = 0.0;
    for tick in 0..64 {
        let inputs = policy.sense(
            &agent,
            &world,
            std::slice::from_ref(&agent),
            tick + training_ticks,
            config,
        );
        let bias = policy.bias(&inputs, config);
        let (action, x, y) =
            cognitive_action(&agent, &world, &run, FACTORIAL_ARMS[1], tick, bias.as_ref());
        agent.x = x;
        agent.y = y;
        agent.last_action = action;
        let index = world.index(x, y);
        let mut reward = -0.1_f64;
        let mut energy_delta = -0.1_f32;
        if world.food[index] >= 0.12 {
            world.food[index] -= 0.12;
            reward += 1.0;
            energy_delta += 0.72;
        }
        let mut hazard = DetRng::new(keyed_seed(arena_seed, tick, org.id, 0x4841_5a41_5244));
        if hazard.unit_f32() < world.hazard[index] * 0.35 {
            reward -= 1.0;
            energy_delta -= 1.35;
        }
        // Parameters and memories are frozen. Transient sensory context follows actual outcomes.
        // These are fixed-horizon non-mortal probes, not survival experiments.
        agent.energy = (agent.energy + energy_delta).clamp(0.0, 16.0);
        policy.previous_reward = reward as f32;
        total += reward;
        world.regrow(tick + 1);
    }
    total
}
fn block(seed: u64, founders: usize, training_ticks: u64) -> Result<Block> {
    let mut teacher = Simulation::new(
        RunConfig {
            seed,
            population: founders,
            ..Default::default()
        },
        FACTORIAL_ARMS[1],
    )?;
    let settings = configs();
    let mut snapshots: BTreeMap<u64, Organism> = teacher
        .population
        .iter()
        .map(|o| (o.id, o.clone()))
        .collect();
    let mut brains: Vec<BTreeMap<u64, Brain>> = (0..6)
        .map(|_| {
            teacher
                .population
                .iter()
                .map(|o| (o.id, Brain::new(o.id, seed)))
                .collect()
        })
        .collect();
    for _ in 0..training_ticks {
        let tick = teacher.tick;
        let inputs: Vec<BTreeMap<_, _>> = brains
            .iter()
            .zip(&settings)
            .map(|(bs, cfg)| {
                teacher
                    .population
                    .iter()
                    .filter(|o| o.id < founders as u64)
                    .map(|o| {
                        (
                            o.id,
                            bs[&o.id].sense(o, &teacher.world, &teacher.population, tick, cfg),
                        )
                    })
                    .collect()
            })
            .collect();
        let prior: BTreeMap<_, _> = teacher
            .population
            .iter()
            .filter(|o| o.id < founders as u64)
            .map(|o| (o.id, (o.food_collected, o.threats_encountered)))
            .collect();
        teacher.step();
        for org in teacher.population.iter().filter(|o| o.id < founders as u64) {
            if let Some(&(food, threats)) = prior.get(&org.id) {
                let reward = -0.1 + (org.food_collected - food) as f32
                    - (org.threats_encountered - threats) as f32;
                for a in 0..6 {
                    brains[a].get_mut(&org.id).expect("founder").acquire(
                        org,
                        inputs[a][&org.id],
                        tick,
                        org.last_action,
                        reward,
                        &settings[a],
                    );
                }
                snapshots.insert(org.id, org.clone());
            }
        }
    }
    let mut utility = [0.0; 6];
    let mut probes = Vec::new();
    for org in snapshots.values() {
        for case in 0..4 {
            let values = std::array::from_fn(|a| {
                evaluate(
                    org,
                    &brains[a][&org.id],
                    &settings[a],
                    seed,
                    case,
                    training_ticks,
                )
            });
            for a in 0..6 {
                utility[a] += values[a] / (founders * 4) as f64;
            }
            probes.push(Probe {
                organism_id: org.id,
                case,
                arena_seed: keyed_seed(seed, case as u64, org.id, 0x4845_4c44),
                decisions: 64,
                utility: values,
            });
        }
    }
    Ok(Block {
        seed,
        utility,
        trained_founders: snapshots.len(),
        evaluation_decisions: (founders * 4 * 64 * 6) as u64,
        probes,
    })
}
fn contrast(name: &str, blocks: &[Block], a: usize, b: usize) -> Contrast {
    let per_seed: Vec<_> = blocks.iter().map(|x| x.utility[a] - x.utility[b]).collect();
    let mean = per_seed.iter().sum::<f64>() / per_seed.len() as f64;
    let mut rng = DetRng::new(keyed_seed(MASTER, a as u64, b as u64, 0x414e_414c));
    let mut bootstrap: Vec<f64> = (0..4096)
        .map(|_| {
            (0..per_seed.len())
                .map(|_| per_seed[rng.index(per_seed.len())])
                .sum::<f64>()
                / per_seed.len() as f64
        })
        .collect();
    bootstrap.sort_by(f64::total_cmp);
    Contrast {
        name: name.into(),
        per_seed,
        mean,
        ci95: [bootstrap[102], bootstrap[3993]],
    }
}
pub fn run(seed_blocks: u8, founders: usize, training_ticks: u64) -> Result<Archive> {
    ensure!(
        (4..=16).contains(&seed_blocks)
            && (4..=16).contains(&founders)
            && (24..=96).contains(&training_ticks),
        "study budget outside registered limits"
    );
    let blocks = (0..u64::from(seed_blocks))
        .map(|i| {
            block(
                keyed_seed(MASTER, i, 0, 0x424c_4f43),
                founders,
                training_ticks,
            )
        })
        .collect::<Result<Vec<_>>>()?;
    let contrasts = [
        ("hierarchical memory / global", 1, 0),
        ("contextual / legacy memory", 2, 0),
        ("hierarchical memory / contextual", 3, 2),
        ("contextual learning / frozen", 3, 4),
        ("true location / displaced query", 3, 5),
    ]
    .into_iter()
    .map(|(n, a, b)| contrast(n, &blocks, a, b))
    .collect();
    Ok(Archive {
        protocol: PROTOCOL.into(),
        model: crate::noctilucent::MODEL.into(),
        seed_blocks,
        founders,
        training_ticks,
        heldout_worlds: 4,
        decisions_per_founder: 64,
        configurations: configs().to_vec(),
        blocks,
        contrasts,
    })
}
pub fn audit(bytes: &[u8]) -> Result<Archive> {
    let archive: Archive = serde_json::from_slice(bytes)?;
    ensure!(
        archive.protocol == PROTOCOL && archive.model == crate::noctilucent::MODEL,
        "unsupported cognitive study"
    );
    let reproduced = run(
        archive.seed_blocks,
        archive.founders,
        archive.training_ticks,
    )?;
    ensure!(
        serde_json::to_vec_pretty(&reproduced)? == bytes,
        "cognitive study replay differs"
    );
    Ok(reproduced)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn yoked_study_has_matched_exposure_and_rejects_edited_evidence() {
        let a = run(4, 4, 24).unwrap();
        assert!(
            a.blocks
                .iter()
                .all(|b| b.trained_founders == 4 && b.evaluation_decisions == 6144)
        );
        let bytes = serde_json::to_vec_pretty(&a).unwrap();
        audit(&bytes).unwrap();
        let mut changed = a;
        changed.blocks[0].utility[0] += 1.0;
        assert!(audit(&serde_json::to_vec_pretty(&changed).unwrap()).is_err());
    }
}

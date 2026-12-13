//! Yoked-group, fixed-budget contrast of joint dream habitats and matched controls.
use crate::{
    collective::{self, SharedMode, Transfer},
    counterfactual::{HORIZON, Provenance},
    model::{FACTORIAL_ARMS, Organism, RunConfig, Treatment},
    rng::{DetRng, keyed_seed},
    sim::{Simulation, probe_action},
    world::World,
};
use anyhow::ensure;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub(crate) const SAMPLE_TICKS: [u64; 4] = [24, 36, 48, 60];
pub(crate) const PROBE_TICKS: usize = 8;
pub(crate) const GROUPS_PER_SNAPSHOT: usize = 64;
pub(crate) const ARMS: [(SharedMode, bool); 5] = [
    (SharedMode::SharedHabitat, true),
    (SharedMode::PartitionedRooms, true),
    (SharedMode::ExchangeControl, true),
    (SharedMode::SharedHabitat, false),
    (SharedMode::PartitionedRooms, false),
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Trial {
    pub mode: SharedMode,
    pub updates_enabled: bool,
    pub dream_decisions: usize,
    pub initial_food_quanta: u32,
    pub final_food_quanta: u32,
    pub contested_dream_cells: u16,
    pub anchor: Provenance,
    pub consolidation: Vec<(u64, f32)>,
    pub trace_transfers: Vec<TransferRecord>,
    pub probe: Probe,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TransferRecord {
    pub donor: u64,
    pub receiver: u64,
    pub original_source: u64,
    pub original_tick: u64,
    pub memory_id: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Probe {
    pub actions: Vec<Vec<u8>>,
    pub food_collected: u32,
    pub simultaneous_contests: u32,
    pub net_resource_utility: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Group {
    pub id: u64,
    pub tick: u64,
    pub members: Vec<u64>,
    pub heldout_seed: u64,
    pub trial: Vec<Trial>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Block {
    pub seed: u64,
    pub eligible_groups: usize,
    pub omitted_by_cap: usize,
    pub missing_waking_anchor: usize,
    pub groups: Vec<Group>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Contrast {
    pub name: String,
    pub mean: f64,
    pub by_seed: Vec<f64>,
    pub bootstrap_95: [f64; 2],
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Archive {
    pub schema_version: u32,
    pub model_version: String,
    pub rng_version: String,
    pub seed: u64,
    pub blocks: Vec<Block>,
    pub contrasts: Vec<Contrast>,
}

fn probe(agents: Vec<Organism>, config: &RunConfig, group_tick: u64) -> anyhow::Result<Probe> {
    let world = World::new(config.world_width, config.world_height, config.seed)?;
    Ok(probe_in_world(agents, config, group_tick, world))
}

fn probe_in_world(
    mut agents: Vec<Organism>,
    config: &RunConfig,
    group_tick: u64,
    mut world: World,
) -> Probe {
    let cx = world.width / 2;
    let cy = world.height / 2;
    for (a, (x, y)) in agents
        .iter_mut()
        .zip([(cx, cy), (cx - 1, cy), (cx + 1, cy), (cx, cy - 1)])
    {
        a.x = x;
        a.y = y;
    }
    let mut result = Probe {
        actions: Vec::with_capacity(PROBE_TICKS),
        food_collected: 0,
        simultaneous_contests: 0,
        net_resource_utility: 0.0,
    };
    let mut balances = vec![0.0; agents.len()];
    for t in 0..PROBE_TICKS {
        let decisions: Vec<_> = agents
            .iter()
            .map(|a| probe_action(a, &world, config, group_tick + t as u64))
            .collect();
        let mut by_cell = BTreeMap::<usize, Vec<usize>>::new();
        for (i, &(action, x, y)) in decisions.iter().enumerate() {
            let cell = world.index(x, y);
            balances[i] -= f64::from(world.hazard[cell]) + if action == 0 { 0.0 } else { 0.045 };
            by_cell.entry(cell).or_default().push(i);
            agents[i].x = x;
            agents[i].y = y;
        }
        for (cell, ids) in by_cell {
            let mut awards = 0;
            let offset = (keyed_seed(config.seed, t as u64, cell as u64, 0x4348_4f52)
                % ids.len() as u64) as usize;
            for ix in 0..ids.len() {
                if world.food[cell] < 0.12 {
                    break;
                }
                world.food[cell] -= 0.12;
                result.food_collected += 1;
                awards += 1;
                balances[ids[(ix + offset) % ids.len()]] += 1.0;
            }
            if ids.len() > 1 && awards < ids.len() {
                result.simultaneous_contests += 1;
            }
        }
        result.actions.push(decisions.iter().map(|d| d.0).collect());
    }
    result.net_resource_utility =
        balances.iter().sum::<f64>() / (agents.len() * PROBE_TICKS) as f64;
    result
}

fn trace(
    donor_snapshot: &[Organism],
    after: &[Organism],
    t: &Transfer,
) -> anyhow::Result<TransferRecord> {
    let donor = donor_snapshot.iter().find(|a| a.id == t.donor);
    let receiver = after.iter().find(|a| a.id == t.receiver);
    let same = |m: &crate::model::Memory| {
        m.id == t.memory_id && m.source_id == t.original_source && m.created_tick == t.original_tick
    };
    ensure!(
        donor.is_some_and(|a| a.memories.iter().any(same))
            && receiver.is_some_and(|a| a.memories.iter().any(same)),
        "a direct transfer did not conserve its waking provenance"
    );
    Ok(TransferRecord {
        donor: t.donor,
        receiver: t.receiver,
        original_source: t.original_source,
        original_tick: t.original_tick,
        memory_id: t.memory_id,
    })
}

fn block(
    seed: u64,
    mut layouts: Option<&mut crate::chorus_sensitivity::LayoutProbes>,
) -> anyhow::Result<Block> {
    let config = RunConfig {
        seed,
        population: 24,
        world_width: 24,
        world_height: 24,
        ..Default::default()
    };
    // Fixed shared reference exposure. No treatment is fed back into it.
    let mut waking = Simulation::new(config.clone(), FACTORIAL_ARMS[1])?;
    let mut groups = Vec::new();
    let mut eligible_groups = 0;
    let mut omitted_by_cap = 0;
    let mut missing_waking_anchor = 0;
    for tick in SAMPLE_TICKS {
        while waking.tick < tick {
            waking.step();
        }
        let mut sampled = waking.population.clone();
        let rosters = crate::shared_dream::compose(
            &mut sampled,
            tick,
            &config,
            Treatment {
                dreams: true,
                exchange: false,
                learning: false,
                shared_dreams: true,
                trace_storage: true,
            },
        );
        eligible_groups += rosters.len();
        omitted_by_cap += rosters.len().saturating_sub(GROUPS_PER_SNAPSHOT);
        for (roster_n, roster) in rosters.into_iter().take(GROUPS_PER_SNAPSHOT).enumerate() {
            let pre: Vec<_> = roster
                .participant_ids
                .iter()
                .map(|id| {
                    waking
                        .population
                        .iter()
                        .find(|o| o.id == *id)
                        .cloned()
                        .expect("composed from waking")
                })
                .collect();
            let index: BTreeMap<_, _> = pre.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
            // Odd wrapping multiplier and disjoint ordinal lanes avoid overlapping block/held-out seeds.
            let heldout_seed = seed.wrapping_add(
                (1 + tick * 64 + roster_n as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15),
            );
            let mut trials: Vec<Trial> = Vec::with_capacity(ARMS.len());
            let mut layout_probes =
                Vec::with_capacity(if layouts.is_some() { ARMS.len() } else { 0 });
            for (shared_mode, learn) in ARMS {
                let mut after = pre.clone();
                let arm = RunConfig {
                    shared_mode,
                    ..config.clone()
                };
                let Some(scene) =
                    collective::execute(&mut after, &index, &waking.world, &roster, &arm, learn)
                else {
                    ensure!(
                        trials.is_empty(),
                        "matched roster lost its provenance in one arm"
                    );
                    break;
                };
                ensure!(scene.valid(&arm, tick), "invalid synthetic scene ledger");
                let transfer = scene
                    .direct_transfers
                    .iter()
                    .map(|t| trace(&pre, &after, t))
                    .collect::<anyhow::Result<_>>()?;
                let heldout = RunConfig {
                    seed: heldout_seed,
                    ..config.clone()
                };
                if layouts.is_some() {
                    let [a, b, c] = crate::chorus_sensitivity::LAYOUTS;
                    let experiment = |layout: crate::chorus_sensitivity::Layout| {
                        let w = layout.world(
                            heldout.world_width,
                            heldout.world_height,
                            heldout.seed,
                        )?;
                        Ok::<Probe, anyhow::Error>(probe_in_world(after.clone(), &heldout, tick, w))
                    };
                    layout_probes.push([experiment(a)?, experiment(b)?, experiment(c)?]);
                }
                trials.push(Trial {
                    mode: shared_mode,
                    updates_enabled: learn,
                    dream_decisions: scene.participants.iter().map(|p| p.moves.len()).sum(),
                    initial_food_quanta: scene.starting_food,
                    final_food_quanta: scene.remaining_food,
                    contested_dream_cells: scene.contested_cells,
                    anchor: scene.anchor,
                    consolidation: scene
                        .participants
                        .iter()
                        .map(|p| (p.id, p.applied_delta))
                        .collect(),
                    trace_transfers: transfer,
                    probe: probe(after, &heldout, tick)?,
                });
            }
            if trials.is_empty() {
                missing_waking_anchor += 1;
                continue;
            }
            ensure!(
                trials.len() == ARMS.len()
                    && trials
                        .iter()
                        .all(|t| t.dream_decisions == pre.len() * HORIZON
                            && t.initial_food_quanta == trials[0].initial_food_quanta
                            && t.anchor == trials[0].anchor),
                "group arms do not share the same provenance, supply and decision budget"
            );
            ensure!(
                trials[3].probe == trials[4].probe,
                "frozen negative control changed"
            );
            if let Some(layouts) = layouts.as_deref_mut() {
                let paired = layout_probes
                    .try_into()
                    .map_err(|_| anyhow::anyhow!("missing paired layout arm"))?;
                ensure!(
                    layouts.insert(roster.id, paired).is_none(),
                    "duplicate roster id"
                );
            }
            groups.push(Group {
                id: roster.id,
                tick,
                members: roster.participant_ids,
                heldout_seed,
                trial: trials,
            });
        }
    }
    ensure!(!groups.is_empty(), "seed {seed} produced no eligible group");
    ensure!(
        groups.len() + omitted_by_cap + missing_waking_anchor == eligible_groups,
        "unaccounted group"
    );
    Ok(Block {
        seed,
        eligible_groups,
        omitted_by_cap,
        missing_waking_anchor,
        groups,
    })
}

fn summarize(
    name: &str,
    blocks: &[Block],
    treatment: usize,
    control: usize,
    seed: u64,
) -> Contrast {
    let by_seed: Vec<f64> = blocks
        .iter()
        .map(|b| {
            b.groups
                .iter()
                .map(|g| {
                    g.trial[treatment].probe.net_resource_utility
                        - g.trial[control].probe.net_resource_utility
                })
                .sum::<f64>()
                / b.groups.len() as f64
        })
        .collect();
    let n = by_seed.len();
    let mean = by_seed.iter().sum::<f64>() / n as f64;
    let mut rng = DetRng::new(seed);
    let mut bootstrap: Vec<_> = (0..2000)
        .map(|_| (0..n).map(|_| by_seed[rng.index(n)]).sum::<f64>() / n as f64)
        .collect();
    bootstrap.sort_by(f64::total_cmp);
    Contrast {
        name: name.to_owned(),
        mean,
        by_seed,
        bootstrap_95: [bootstrap[50], bootstrap[1949]],
    }
}

pub(crate) fn contrasts_for(seed: u64, blocks: &[Block]) -> Vec<Contrast> {
    [
        summarize(
            "shared vs partitioned with consolidation",
            blocks,
            0,
            1,
            seed,
        ),
        summarize(
            "shared consolidation vs direct exchange",
            blocks,
            0,
            2,
            seed.wrapping_add(1),
        ),
        summarize(
            "shared frozen vs partitioned frozen",
            blocks,
            3,
            4,
            seed.wrapping_add(2),
        ),
    ]
    .to_vec()
}

pub fn run(seed: u64, count: u8) -> anyhow::Result<Archive> {
    run_impl(seed, count, false).map(|(archive, _)| archive)
}

pub(crate) fn run_with_layouts(
    seed: u64,
    count: u8,
) -> anyhow::Result<(Archive, Vec<crate::chorus_sensitivity::LayoutProbes>)> {
    run_impl(seed, count, true)
}

fn run_impl(
    seed: u64,
    count: u8,
    collect_layouts: bool,
) -> anyhow::Result<(Archive, Vec<crate::chorus_sensitivity::LayoutProbes>)> {
    ensure!(
        (4..=24).contains(&count),
        "chorus requires 4–24 seed blocks"
    );
    let mut blocks = Vec::with_capacity(count.into());
    let mut probes = Vec::new();
    for i in 0..u64::from(count) {
        let pair_seed = block_seed(seed, i);
        let mut layout = BTreeMap::new();
        blocks.push(block(pair_seed, collect_layouts.then_some(&mut layout))?);
        if collect_layouts {
            probes.push(layout);
        }
    }
    let contrasts = contrasts_for(seed, &blocks);
    Ok((
        Archive {
            schema_version: 1,
            model_version: crate::MODEL_VERSION.to_owned(),
            rng_version: crate::RNG_VERSION.to_owned(),
            seed,
            blocks,
            contrasts,
        },
        probes,
    ))
}

pub(crate) fn block_seed(seed: u64, i: u64) -> u64 {
    seed.wrapping_add((i * 4096).wrapping_mul(0x9e37_79b9_7f4a_7c15))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn waking_probe_detects_a_known_rewarding_policy_change() {
        let config = RunConfig {
            seed: 44_041,
            world_width: 12,
            world_height: 12,
            population: 4,
            ..Default::default()
        };
        let reference = Simulation::new(config.clone(), FACTORIAL_ARMS[1]).unwrap();
        let mut world = reference.world;
        world.food.fill(0.0);
        world.hazard.fill(0.0);
        let east = world.index(world.width / 2 + 1, world.height / 2);
        world.food[east] = 0.125; // Enough for exactly one 0.12 harvest.
        let mut frozen = reference.population[0].clone();
        frozen.genome.exploration = 0.05;
        frozen.q_values[0] = 1.0; // Safe default: stay.
        let mut changed = frozen.clone();
        changed.q_values[2] = 1.0; // Bounded east bias; all else identical.
        let control = probe_in_world(vec![frozen.clone()], &config, 24, world.clone());
        let twin = probe_in_world(vec![frozen], &config, 24, world.clone());
        let positive = probe_in_world(vec![changed], &config, 24, world);
        assert_eq!(control, twin);
        assert_eq!(control.actions, vec![vec![0]; PROBE_TICKS]);
        assert_eq!(control.food_collected, 0);
        assert_eq!(control.net_resource_utility, 0.0);
        assert_eq!(positive.actions[0], vec![2]);
        assert_eq!(positive.food_collected, 1);
        assert_eq!(positive.simultaneous_contests, 0);
        let moves = positive
            .actions
            .iter()
            .filter(|actions| actions[0] != 0)
            .count();
        let expected = (1.0 - 0.045 * moves as f64) / PROBE_TICKS as f64;
        assert!((positive.net_resource_utility - expected).abs() < 1e-12);
        assert!(positive.net_resource_utility > control.net_resource_utility);
    }

    #[test]
    fn real_yoked_rosters_match_work_and_replay() {
        let run_on = |threads| {
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .unwrap()
                .install(|| run(44_041, 4))
                .unwrap()
        };
        let archive = run_on(1);
        assert_eq!(
            serde_json::to_vec(&archive).unwrap(),
            serde_json::to_vec(&run_on(3)).unwrap()
        );
        let mut seeds = BTreeSet::new();
        assert!(archive.blocks.iter().all(|b| seeds.insert(b.seed)));
        assert!(
            archive
                .blocks
                .iter()
                .flat_map(|b| &b.groups)
                .all(|g| seeds.insert(g.heldout_seed))
        );
        assert_eq!(archive.contrasts[2].by_seed, vec![0.0; 4]);
        assert!(
            archive
                .blocks
                .iter()
                .flat_map(|b| &b.groups)
                .any(|g| !g.trial[2].trace_transfers.is_empty())
        );
        assert!(run(44_041, 0).is_err());
    }
}

//! Read-only checks and a standalone, script-free visualization of paired outcomes.
use crate::{
    chorus::{
        ARMS, Archive, Contrast, GROUPS_PER_SNAPSHOT, PROBE_TICKS, SAMPLE_TICKS, contrasts_for,
    },
    collective::SharedMode,
    counterfactual::{HORIZON, SIDE},
    model::RunConfig,
    rng::keyed_seed,
};
use anyhow::ensure;
use std::{collections::BTreeSet, fmt::Write};

const SEED_STRIDE: u64 = 0x9e37_79b9_7f4a_7c15;
const ARM_NAMES: [&str; 5] = [
    "Shared + consolidation",
    "Partitioned + consolidation",
    "Direct trace exchange",
    "Shared frozen",
    "Partitioned frozen",
];

#[derive(Clone, Copy, Default)]
struct Counts {
    food: u64,
    contests: u64,
    transfers: u64,
}

pub struct Audited {
    pub seed_blocks: usize,
    pub groups: usize,
    pub decisions_per_arm: usize,
    counts: [Counts; 5],
    contrasts: Vec<Contrast>,
}

fn approximately(a: f64, b: f64) -> bool {
    a.is_finite() && b.is_finite() && (a - b).abs() <= 8.0 * f64::EPSILON
}

pub fn audit(archive: &Archive) -> anyhow::Result<Audited> {
    ensure!(archive.schema_version == 1, "unsupported chorus schema");
    ensure!(
        archive.model_version == crate::MODEL_VERSION && archive.rng_version == crate::RNG_VERSION,
        "unsupported chorus model or RNG"
    );
    ensure!(
        (4..=24).contains(&archive.blocks.len()),
        "invalid seed block count"
    );
    let geometry = RunConfig {
        world_width: 24,
        world_height: 24,
        ..Default::default()
    };
    let mut report = Audited {
        seed_blocks: archive.blocks.len(),
        groups: 0,
        decisions_per_arm: 0,
        counts: Default::default(),
        contrasts: Vec::new(),
    };
    let mut unique_seeds = BTreeSet::new();
    let mut unique_groups = BTreeSet::new();
    for (i, b) in archive.blocks.iter().enumerate() {
        let expected = archive
            .seed
            .wrapping_add((i as u64 * 4096).wrapping_mul(SEED_STRIDE));
        ensure!(
            b.seed == expected && unique_seeds.insert(b.seed),
            "wrong training seed in block {i}"
        );
        ensure!(
            (1..=SAMPLE_TICKS.len() * GROUPS_PER_SNAPSHOT).contains(&b.groups.len())
                && b.groups
                    .len()
                    .checked_add(b.omitted_by_cap)
                    .and_then(|n| n.checked_add(b.missing_waking_anchor))
                    == Some(b.eligible_groups),
            "invalid group accounting in block {i}"
        );
        let mut tick_counts = [0_usize; SAMPLE_TICKS.len()];
        let mut previous = 0;
        for g in &b.groups {
            let n = g.members.len();
            let tick = SAMPLE_TICKS
                .iter()
                .position(|&t| g.tick == t)
                .ok_or_else(|| anyhow::anyhow!("invalid group tick in block {i}"))?;
            tick_counts[tick] += 1;
            ensure!(
                tick_counts[tick] <= GROUPS_PER_SNAPSHOT
                    && g.tick >= previous
                    && (2..=4).contains(&n)
                    && g.members.windows(2).all(|w| w[0] < w[1])
                    && g.id == keyed_seed(b.seed, g.tick, g.members[0], 0x5348_4152_4544)
                    && unique_groups.insert(g.id),
                "invalid group identity or roster at tick {}",
                g.tick
            );
            previous = g.tick;
            ensure!(
                (0..GROUPS_PER_SNAPSHOT).any(|slot| {
                    b.seed
                        .wrapping_add((1 + g.tick * 64 + slot as u64).wrapping_mul(SEED_STRIDE))
                        == g.heldout_seed
                }) && unique_seeds.insert(g.heldout_seed),
                "invalid held-out seed for group {}",
                g.id
            );
            ensure!(
                g.trial.len() == ARMS.len(),
                "invalid number of arms for group {}",
                g.id
            );
            let reference = &g.trial[0];
            for (a, (t, &(mode, active))) in g.trial.iter().zip(&ARMS).enumerate() {
                ensure!(
                    t.mode == mode
                        && t.updates_enabled == active
                        && t.dream_decisions == n * HORIZON
                        && t.anchor == reference.anchor
                        && t.anchor.original_tick <= g.tick
                        && t.anchor.observation.valid(&geometry)
                        && t.initial_food_quanta == reference.initial_food_quanta
                        && t.initial_food_quanta <= (SIDE * SIDE * 10_000) as u32
                        && t.final_food_quanta <= t.initial_food_quanta
                        && t.initial_food_quanta - t.final_food_quanta
                            <= (n * HORIZON * 1200) as u32
                        && t.contested_dream_cells <= (HORIZON * n / 2) as u16
                        && (mode == SharedMode::SharedHabitat || t.contested_dream_cells == 0),
                    "invalid work, anchor, or supply in group {} arm {a}",
                    g.id
                );
                let has_delta = active && mode != SharedMode::ExchangeControl;
                ensure!(
                    t.consolidation.len() == n
                        && t.consolidation
                            .iter()
                            .zip(&g.members)
                            .all(|(&(id, d), &member)| id == member
                                && d.is_finite()
                                && (if has_delta {
                                    (0.0..=0.030_001).contains(&d)
                                } else {
                                    d == 0.0
                                })),
                    "invalid consolidation in group {} arm {a}",
                    g.id
                );
                let mut donors = BTreeSet::new();
                ensure!(
                    (mode == SharedMode::ExchangeControl || t.trace_transfers.is_empty())
                        && t.trace_transfers.iter().all(|transfer| {
                            g.members
                                .iter()
                                .position(|&id| id == transfer.donor)
                                .is_some_and(|d| {
                                    g.members[(d + 1) % n] == transfer.receiver
                                        && donors.insert(transfer.donor)
                                        && transfer.original_tick <= g.tick
                                })
                        }),
                    "invalid direct transfer in group {} arm {a}",
                    g.id
                );
                let p = &t.probe;
                ensure!(
                    p.actions.len() == PROBE_TICKS
                        && p.actions
                            .iter()
                            .all(|row| row.len() == n && row.iter().all(|&move_id| move_id < 5))
                        && p.food_collected <= (n * PROBE_TICKS) as u32
                        && p.simultaneous_contests <= (n * PROBE_TICKS / 2) as u32
                        && (-0.25..=1.0).contains(&p.net_resource_utility),
                    "invalid held-out probe in group {} arm {a}",
                    g.id
                );
                report.counts[a].food += u64::from(p.food_collected);
                report.counts[a].contests += u64::from(p.simultaneous_contests);
                report.counts[a].transfers += t.trace_transfers.len() as u64;
            }
            ensure!(
                g.trial[3].probe == g.trial[4].probe,
                "frozen controls differ in group {}",
                g.id
            );
            report.groups += 1;
            report.decisions_per_arm += reference.dream_decisions;
        }
    }
    let actual = contrasts_for(archive.seed, &archive.blocks);
    ensure!(
        archive.contrasts.len() == actual.len(),
        "invalid contrast count"
    );
    for (a, b) in archive.contrasts.iter().zip(&actual) {
        ensure!(
            a.name == b.name
                && approximately(a.mean, b.mean)
                && a.by_seed.len() == b.by_seed.len()
                && a.by_seed
                    .iter()
                    .zip(&b.by_seed)
                    .all(|(&u, &v)| approximately(u, v))
                && a.bootstrap_95
                    .iter()
                    .zip(&b.bootstrap_95)
                    .all(|(&u, &v)| approximately(u, v)),
            "contrast does not match recorded probes: {}",
            b.name
        );
    }
    report.contrasts = actual;
    Ok(report)
}

impl Audited {
    /// The SVG contains no scripts, dependencies, or interpolated archive strings.
    pub fn svg(&self) -> String {
        let w = 1040.0;
        let max = self
            .contrasts
            .iter()
            .flat_map(|c| c.by_seed.iter().chain(&c.bootstrap_95))
            .map(|x| x.abs())
            .fold(0.0, f64::max);
        let span = if max == 0.0 {
            0.001
        } else {
            (max * 1.12).max(0.000_001)
        };
        let position = |v: f64| 780.0 + v / span * 205.0;
        let mut s = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} 565" role="img" aria-labelledby="title desc">
<title id="title">Yoked Chorus — paired seed outcomes</title>
<desc id="desc">Positive effects favor the first condition. Dots are independent seed blocks, lines exploratory 95 percent intervals, and diamonds means.</desc>
<rect width="{w}" height="565" fill="#131020"/>
<g font-family="system-ui, sans-serif" fill="#f5edff">
<text x="28" y="46" font-size="30" font-weight="700">Yoked Chorus</text>
<text x="28" y="75" font-size="16" fill="#d1bddf">{} seed blocks · {} matched groups · {} dream decisions per arm</text>
<text x="28" y="102" font-size="14" fill="#d1bddf">Paired change in utility per agent-decision · dots: seeds · line: exploratory 95% interval · diamond: mean</text>"##,
            self.seed_blocks, self.groups, self.decisions_per_arm
        );
        write!(s,r##"<path d="M 780 125 V 342" stroke="#937bb0" stroke-dasharray="4 5"/><text x="575" y="125" font-size="13">{:+.6}</text><text x="780" y="125" text-anchor="middle" font-size="13">0</text><text x="985" y="125" text-anchor="end" font-size="13">{:+.6}</text>"##,-span,span).unwrap();
        for (i, c) in self.contrasts.iter().enumerate() {
            let y = 156 + i * 65;
            let [lo, hi] = c.bootstrap_95;
            let x = position(c.mean);
            let label = [
                "Shared vs partitioned, both consolidating",
                "Shared consolidation vs direct trace exchange",
                "Shared frozen vs partitioned frozen",
            ][i];
            write!(s,r##"<text x="28" y="{y}" font-size="16">{label}</text><text x="28" y="{}" font-size="13" fill="#d1bddf">mean {:+.6} · interval [{:+.6}, {:+.6}]</text><line x1="{:.2}" y1="{}" x2="{:.2}" y2="{}" stroke="#dab9ff" stroke-width="4" stroke-linecap="round"/>"##,y+22,c.mean,lo,hi,position(lo),y+12,position(hi),y+12).unwrap();
            for (n, &v) in c.by_seed.iter().enumerate() {
                write!(s,r##"<circle cx="{:.2}" cy="{}" r="3.3" fill="#9ce7e6" opacity="0.82"><title>Seed block {}: {v:+.8}</title></circle>"##,position(v),y+17+n%5*4,n+1).unwrap();
            }
            write!(
                s,
                r##"<path d="M {x:.2} {} l 6 6 l -6 6 l -6 -6 Z" fill="#fff5d1"/>"##,
                y + 6
            )
            .unwrap();
        }
        s.push_str(r##"<path d="M 28 350 H 1012" stroke="#4b3c62"/><text x="28" y="380" font-size="17" font-weight="700">Probe totals (descriptive, not independent effects)</text><text x="522" y="405" font-size="14">Food harvested</text><text x="684" y="405" font-size="14">Held-out contests</text><text x="863" y="405" font-size="14">Trace transfers</text>"##);
        for (i, c) in self.counts.iter().enumerate() {
            let y = 429 + i * 23;
            write!(s,r#"<text x="28" y="{y}" font-size="14">{}</text><text x="535" y="{y}" font-size="14">{}</text><text x="696" y="{y}" font-size="14">{}</text><text x="876" y="{y}" font-size="14">{}</text>"#,ARM_NAMES[i],c.food,c.contests,c.transfers).unwrap();
        }
        s.push_str(r##"<text x="28" y="550" font-size="12" fill="#d1bddf">An interval crossing zero does not establish a benefit or disadvantage. This is a bounded synthetic probe.</text></g></svg>"##);
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authentic_archive_audits_and_tampered_work_or_summary_fails() {
        let source = crate::chorus::run(44_041, 4).unwrap();
        let mut archive: Archive =
            serde_json::from_slice(&serde_json::to_vec_pretty(&source).unwrap()).unwrap();
        let verified = audit(&archive).unwrap();
        assert!(verified.groups > 0);
        assert_eq!(verified.contrasts[2].by_seed, [0.0; 4]);
        let svg = verified.svg();
        assert!(
            svg.contains("Seed block 4")
                && svg.contains("exploratory 95%")
                && !svg.contains("<script")
        );
        archive.blocks[0].groups[0].trial[1].dream_decisions += 1;
        assert!(audit(&archive).is_err());
        archive.blocks[0].groups[0].trial[1].dream_decisions -= 1;
        archive.contrasts[0].mean += 0.1;
        assert!(audit(&archive).is_err());
    }
}

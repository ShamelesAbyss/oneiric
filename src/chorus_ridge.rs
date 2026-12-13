//! Fixed, fresh-seed test of the bank-minus-ridge paired interaction.
use crate::{chorus::Block, chorus_sensitivity};
use anyhow::ensure;
use serde::{Deserialize, Serialize};

const SEED: u64 = 0x5249_4447_455f_0001;
const COUNT: u8 = 16;
const EXPLORATORY_SEED: u64 = 44_041;
const PROTOCOL: &str = "chorus-ridge-v1";

#[derive(Clone, Serialize, Deserialize)]
pub struct Effect {
    pub seed: u64,
    pub paired_rosters: usize,
    pub bank_shared_minus_partitioned: f64,
    pub ridge_shared_minus_partitioned: f64,
    pub bank_minus_ridge: f64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Archive {
    pub protocol: String,
    pub blocks: Vec<Effect>,
    pub mean_bank_minus_ridge: f64,
    pub positive: usize,
    pub negative: usize,
    pub ties: usize,
    pub one_sided_exact_sign_p: f64,
    pub underlying: chorus_sensitivity::Archive,
}

fn binomial_tail(positive: usize, negative: usize) -> f64 {
    let n = positive + negative;
    debug_assert!(n <= COUNT as usize);
    let mut coefficient = 1u64;
    let mut tail = 0u64;
    for k in 0..=n {
        if k >= positive {
            tail += coefficient;
        }
        if k < n {
            coefficient = coefficient * (n - k) as u64 / (k + 1) as u64;
        }
    }
    tail as f64 / (1u64 << n) as f64
}

fn block_effect(
    block: &Block,
    probes: &chorus_sensitivity::LayoutProbes,
) -> anyhow::Result<Effect> {
    let mut bank = 0.0;
    let mut ridge = 0.0;
    let mut paired = 0.0;
    for group in &block.groups {
        let p = probes
            .get(&group.id)
            .ok_or_else(|| anyhow::anyhow!("missing paired roster"))?;
        ensure!(
            p[3][1] == p[4][1] && p[3][2] == p[4][2],
            "frozen control diverged"
        );
        let b = p[0][1].net_resource_utility - p[1][1].net_resource_utility;
        let r = p[0][2].net_resource_utility - p[1][2].net_resource_utility;
        bank += b;
        ridge += r;
        paired += b - r;
    }
    ensure!(!block.groups.is_empty(), "no paired rosters");
    let n = block.groups.len() as f64;
    Ok(Effect {
        seed: block.seed,
        paired_rosters: block.groups.len(),
        bank_shared_minus_partitioned: bank / n,
        ridge_shared_minus_partitioned: ridge / n,
        bank_minus_ridge: paired / n,
    })
}

pub fn run() -> anyhow::Result<Archive> {
    let underlying = chorus_sensitivity::run(SEED, COUNT)?;
    ensure!(
        underlying.reference.blocks.len() == usize::from(COUNT),
        "incorrect seed count"
    );
    let exploratory = (0..12)
        .map(|i| crate::chorus::block_seed(EXPLORATORY_SEED, i))
        .collect::<std::collections::BTreeSet<_>>();
    ensure!(
        underlying
            .reference
            .blocks
            .iter()
            .all(|b| !exploratory.contains(&b.seed)),
        "exploratory seed reused"
    );
    let blocks = underlying
        .reference
        .blocks
        .iter()
        .zip(&underlying.layout_probes_by_block)
        .map(|(block, probes)| block_effect(block, probes))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let mean_bank_minus_ridge =
        blocks.iter().map(|b| b.bank_minus_ridge).sum::<f64>() / f64::from(COUNT);
    let positive = blocks.iter().filter(|b| b.bank_minus_ridge > 0.0).count();
    let negative = blocks.iter().filter(|b| b.bank_minus_ridge < 0.0).count();
    let ties = blocks.len() - positive - negative;
    Ok(Archive {
        protocol: PROTOCOL.into(),
        blocks,
        mean_bank_minus_ridge,
        positive,
        negative,
        ties,
        one_sided_exact_sign_p: binomial_tail(positive, negative),
        underlying,
    })
}

pub struct VerifiedArchive(Archive);

impl VerifiedArchive {
    pub(crate) fn into_desk_report(self) -> crate::ridge_desk::Report {
        let a = self.0;
        crate::ridge_desk::Report {
            paired_rosters: a.blocks.iter().map(|b| b.paired_rosters).sum(),
            blocks: a.blocks,
            positive: a.positive,
            negative: a.negative,
            ties: a.ties,
            mean: a.mean_bank_minus_ridge,
            one_sided_exact_sign_p: a.one_sided_exact_sign_p,
        }
    }

    pub fn svg(&self) -> String {
        crate::ridge_observatory::svg(&self.0)
    }
    pub fn seed_csv(&self) -> String {
        crate::ridge_ledger::seeds(&self.0)
    }
    pub fn roster_csv(&self) -> String {
        crate::ridge_ledger::rosters(&self.0)
    }
}

/// Regenerate the canonical evidence before exposing any values for export.
pub fn audit(bytes: &[u8]) -> anyhow::Result<VerifiedArchive> {
    let archive: Archive = serde_json::from_slice(bytes)?;
    ensure!(archive.protocol == PROTOCOL, "incorrect ridge protocol");
    let reproduced = run()?;
    ensure!(
        serde_json::to_vec_pretty(&reproduced)? == bytes,
        "ridge replay differs"
    );
    Ok(VerifiedArchive(reproduced))
}

pub fn replay(bytes: &[u8]) -> anyhow::Result<()> {
    audit(bytes).map(|_| ())
}

pub fn replay_svg(bytes: &[u8]) -> anyhow::Result<String> {
    Ok(audit(bytes)?.svg())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_directional_tail_includes_observed_count() {
        assert_eq!(binomial_tail(0, 0), 1.0);
        assert_eq!(binomial_tail(4, 0), 0.0625);
        assert_eq!(binomial_tail(4, 1), 0.1875);
        assert_eq!(binomial_tail(0, 5), 1.0);
        assert_eq!(binomial_tail(16, 0), 1.0 / 65536.0);
    }

    #[test]
    fn paired_interaction_signs_and_archive_reproduce() {
        let result = run().unwrap();
        assert_eq!(result.blocks.len(), usize::from(COUNT));
        assert_eq!(
            result.positive + result.negative + result.ties,
            result.blocks.len()
        );
        for row in &result.blocks {
            assert!(
                (row.bank_shared_minus_partitioned
                    - row.ridge_shared_minus_partitioned
                    - row.bank_minus_ridge)
                    .abs()
                    < 1e-12
            );
        }
        let exact = serde_json::to_vec_pretty(&result).unwrap();
        replay(&exact).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("ridge.json");
        crate::persistence::save_chorus_ridge(&archive, &result).unwrap();
        assert_eq!(std::fs::read(&archive).unwrap(), exact);
        assert!(crate::persistence::save_chorus_ridge(&archive, &result).is_err());
    }
}

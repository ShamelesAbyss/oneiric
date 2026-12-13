//! Prespecified, paired held-out layout sensitivity; no new waking or dream exposure.
use crate::{
    chorus::{self, Block, Contrast, Probe},
    rng::keyed_seed,
    world::World,
};
use anyhow::ensure;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    Checkerboard,
    FoodBank,
    FoodBankWithRidge,
}

pub const LAYOUTS: [Layout; 3] = [
    Layout::Checkerboard,
    Layout::FoodBank,
    Layout::FoodBankWithRidge,
];

impl Layout {
    pub(crate) fn world(self, width: u16, height: u16, seed: u64) -> anyhow::Result<World> {
        ensure!(
            width == 24 && height == 24,
            "layout v1 requires the 24×24 Chorus probe"
        );
        let mut world = World::new(width, height, seed)?;
        let flip = keyed_seed(seed, 0, 0, 0x4c41_594f) & 1 != 0;
        for y in 0..height {
            for x in 0..width {
                let cell = world.index(x, y);
                let available = match self {
                    Self::Checkerboard => ((x + y) % 2 == 0) ^ flip,
                    Self::FoodBank | Self::FoodBankWithRidge => (x >= width / 2) ^ flip,
                };
                world.food[cell] = if available { 0.12 } else { 0.0 };
                if self == Self::FoodBankWithRidge {
                    // High-hazard center seam on the food side. Everywhere else
                    // retains the baseline hazards; this deliberately adds hazard.
                    let boundary = if flip { width / 2 - 1 } else { width / 2 };
                    if x == boundary {
                        world.hazard[cell] = 0.20;
                    }
                }
            }
        }
        Ok(world)
    }
}

pub(crate) type LayoutProbes = BTreeMap<u64, [[Probe; 3]; 5]>;

#[derive(Clone, Serialize, Deserialize)]
pub struct Context {
    pub layout: Layout,
    pub contrasts: Vec<Contrast>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Archive {
    pub schema_version: u32,
    pub protocol: String,
    pub reference: chorus::Archive,
    /// One complete set of arm × layout outcomes per accepted reference roster.
    pub layout_probes_by_block: Vec<LayoutProbes>,
    pub contexts: Vec<Context>,
}

pub fn run(seed: u64, count: u8) -> anyhow::Result<Archive> {
    let (reference, layout_probes_by_block) = chorus::run_with_layouts(seed, count)?;
    let mut contexts = Vec::with_capacity(LAYOUTS.len());
    let mut projected: Vec<Block> = reference.blocks.clone();
    for (layout_ix, layout) in LAYOUTS.into_iter().enumerate() {
        for (block, probes) in projected.iter_mut().zip(&layout_probes_by_block) {
            ensure!(
                block.groups.len() == probes.len(),
                "incomplete layout pairing"
            );
            for group in &mut block.groups {
                let paired = probes
                    .get(&group.id)
                    .ok_or_else(|| anyhow::anyhow!("missing roster"))?;
                ensure!(
                    paired[3][layout_ix] == paired[4][layout_ix],
                    "layout frozen controls diverged"
                );
                for (arm, trial) in group.trial.iter_mut().enumerate() {
                    trial.probe = paired[arm][layout_ix].clone();
                }
            }
        }
        contexts.push(Context {
            layout,
            contrasts: chorus::contrasts_for(seed, &projected),
        });
    }
    Ok(Archive {
        schema_version: 1,
        protocol: "chorus-heldout-layouts-v1".into(),
        reference,
        layout_probes_by_block,
        contexts,
    })
}

/// Verify canonical archive bytes by rerunning all of the paired layout probes.
pub fn replay(bytes: &[u8]) -> anyhow::Result<()> {
    let archived: Archive = serde_json::from_slice(bytes)?;
    ensure!(
        archived.schema_version == 1 && archived.protocol == "chorus-heldout-layouts-v1",
        "unsupported layout archive"
    );
    let count = u8::try_from(archived.reference.blocks.len())?;
    let reproduced = run(archived.reference.seed, count)?;
    ensure!(
        serde_json::to_vec_pretty(&reproduced)? == bytes,
        "independent layout replay differs"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_budget_and_seeded_mirror_are_exact() {
        for seed in [0, 1, 44041, u64::MAX] {
            let fields = LAYOUTS.map(|l| l.world(24, 24, seed).unwrap());
            for w in &fields {
                assert_eq!(w.food.iter().filter(|&&f| f == 0.12).count(), 288);
            }
            assert_eq!(fields[0].hazard, fields[1].hazard);
            assert_eq!(fields[1].food, fields[2].food);
            assert_eq!(
                fields[1]
                    .hazard
                    .iter()
                    .zip(&fields[2].hazard)
                    .filter(|(a, b)| a != b)
                    .count(),
                24
            );
            assert_ne!(fields[0].food, fields[1].food);
        }
    }

    #[test]
    fn paired_protocol_is_reproducible_and_embeds_unmodified_reference() {
        let study = run(44041, 4).unwrap();
        let bytes = serde_json::to_vec(&study).unwrap();
        assert_eq!(bytes, serde_json::to_vec(&run(44041, 4).unwrap()).unwrap());
        assert_eq!(
            serde_json::to_vec(&study.reference).unwrap(),
            serde_json::to_vec(&chorus::run(44041, 4).unwrap()).unwrap()
        );
        for (context, layout) in study.contexts.iter().zip(LAYOUTS) {
            assert_eq!(context.layout, layout);
            assert_eq!(context.contrasts[2].by_seed, vec![0.0; 4]);
        }
        assert!(run(44041, 25).is_err());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("evidence.json");
        crate::persistence::save_chorus_sensitivity(&path, &study).unwrap();
        let saved = std::fs::read(&path).unwrap();
        replay(&saved).unwrap();
        assert!(crate::persistence::save_chorus_sensitivity(&path, &study).is_err());
        let mut corrupted = study;
        corrupted.contexts[0].contrasts[0].mean = 1.0;
        assert!(replay(&serde_json::to_vec_pretty(&corrupted).unwrap()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), saved);
    }
}

use crate::{MODEL_VERSION, experiment::ExperimentArchive, sim::Simulation};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct CheckpointEnvelope {
    schema_version: u32,
    model_version: String,
    rng_version: String,
    simulation: Simulation,
}

pub fn save_checkpoint(path: impl AsRef<Path>, simulation: &Simulation) -> anyhow::Result<()> {
    simulation.validate()?;
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    let file = File::create(&temp)?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(
        &mut writer,
        &CheckpointEnvelope {
            schema_version: 1,
            model_version: MODEL_VERSION.to_owned(),
            rng_version: crate::RNG_VERSION.to_owned(),
            simulation: simulation.clone(),
        },
    )?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    fs::rename(temp, path)?;
    Ok(())
}

pub fn load_checkpoint(path: impl AsRef<Path>) -> anyhow::Result<Simulation> {
    let reader = BufReader::new(File::open(path)?);
    let envelope: CheckpointEnvelope = serde_json::from_reader(reader)?;
    anyhow::ensure!(
        envelope.schema_version == 1,
        "unsupported checkpoint schema version {}",
        envelope.schema_version
    );
    anyhow::ensure!(
        envelope.model_version == MODEL_VERSION,
        "checkpoint model {} differs from this build {}",
        envelope.model_version,
        MODEL_VERSION
    );
    anyhow::ensure!(
        envelope.rng_version == crate::RNG_VERSION,
        "checkpoint uses unsupported RNG version {}",
        envelope.rng_version
    );
    envelope.simulation.validate()?;
    Ok(envelope.simulation)
}

pub fn save_archive(path: impl AsRef<Path>, archive: &ExperimentArchive) -> anyhow::Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    let file = File::create(&temp)?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, archive)?;
    writer.flush()?;
    writer.get_ref().sync_all()?;
    fs::rename(temp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FACTORIAL_ARMS, RunConfig};
    use tempfile::tempdir;

    #[test]
    fn checkpoint_round_trip_preserves_full_simulation() {
        let mut sim = Simulation::new(
            RunConfig {
                population: 8,
                ..Default::default()
            },
            FACTORIAL_ARMS[7],
        )
        .unwrap();
        for _ in 0..13 {
            sim.step();
        }
        let dir = tempdir().unwrap();
        let path = dir.path().join("checkpoint.json");
        save_checkpoint(&path, &sim).unwrap();
        let loaded = load_checkpoint(path).unwrap();
        assert_eq!(sim.tick, loaded.tick);
        assert_eq!(sim.population.len(), loaded.population.len());
        assert_eq!(sim.world.food, loaded.world.food);
        assert_eq!(sim.stats.dream_nodes, loaded.stats.dream_nodes);
    }

    #[test]
    fn checkpoint_round_trip_preserves_trace_storage_treatment() {
        let dir = tempdir().unwrap();
        for (index, arm) in [FACTORIAL_ARMS[0], FACTORIAL_ARMS[16]]
            .into_iter()
            .enumerate()
        {
            let mut sim = Simulation::new(
                RunConfig {
                    population: 8,
                    ..Default::default()
                },
                arm,
            )
            .unwrap();
            for _ in 0..12 {
                sim.step();
            }
            let path = dir.path().join(format!("trace-treatment-{index}.json"));
            save_checkpoint(&path, &sim).unwrap();
            let loaded = load_checkpoint(path).unwrap();
            assert_eq!(loaded.treatment.trace_storage, arm.trace_storage);
            assert_eq!(
                serde_json::to_vec(&sim).unwrap(),
                serde_json::to_vec(&loaded).unwrap()
            );
        }
    }

    #[test]
    fn checkpoint_resume_matches_uninterrupted_trajectory() {
        let cfg = RunConfig {
            seed: 314,
            population: 18,
            ..Default::default()
        };
        let mut uninterrupted = Simulation::new(cfg.clone(), FACTORIAL_ARMS[7]).unwrap();
        for _ in 0..75 {
            uninterrupted.step();
        }
        let mut split = Simulation::new(cfg, FACTORIAL_ARMS[7]).unwrap();
        for _ in 0..31 {
            split.step();
        }
        let dir = tempdir().unwrap();
        let path = dir.path().join("resume.json");
        save_checkpoint(&path, &split).unwrap();
        let mut resumed = load_checkpoint(path).unwrap();
        for _ in 31..75 {
            resumed.step();
        }
        assert_eq!(
            serde_json::to_vec(&uninterrupted).unwrap(),
            serde_json::to_vec(&resumed).unwrap()
        );
    }
}

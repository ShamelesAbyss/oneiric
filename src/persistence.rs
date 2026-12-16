use crate::{MODEL_VERSION, experiment::ExperimentArchive, sim::Simulation};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;

const CHECKPOINT_BYTES: u64 = 128 * 1024 * 1024;
const ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;
const STUDY_BYTES: u64 = 64 * 1024 * 1024;
const CHECKPOINT_SCHEMA: u32 = 1;

#[derive(Serialize)]
struct BorrowedCheckpoint<'a> {
    schema_version: u32,
    model_version: &'a str,
    rng_version: &'a str,
    simulation: &'a Simulation,
}

#[derive(Deserialize)]
struct CheckpointEnvelope {
    schema_version: u32,
    model_version: String,
    rng_version: String,
    simulation: Simulation,
}

struct BoundedWriter<W> {
    inner: W,
    remaining: u64,
}

impl<W: Write> Write for BoundedWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() as u64 > self.remaining {
            return Err(io::Error::other(
                "serialized output exceeds its byte budget",
            ));
        }
        let count = self.inner.write(buf)?;
        self.remaining -= count as u64;
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn atomic_json<T: Serialize>(path: &Path, payload: &T, limit: u64) -> anyhow::Result<()> {
    write_json(path, payload, limit, true)
}

fn write_json<T: Serialize>(
    path: &Path,
    payload: &T,
    limit: u64,
    replace: bool,
) -> anyhow::Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    // An exclusive temporary file on the same filesystem cannot clobber a sibling save.
    let mut temp = tempfile::NamedTempFile::new_in(parent)?;
    {
        let mut writer = BoundedWriter {
            inner: BufWriter::new(temp.as_file_mut()),
            remaining: limit,
        };
        serde_json::to_writer_pretty(&mut writer, payload)?;
        writer.flush()?;
    }
    temp.as_file().sync_all()?;
    if replace {
        temp.persist(path)?;
    } else {
        temp.persist_noclobber(path)?;
    }
    // Keep the directory entry durable on Unix as well as the file contents.
    #[cfg(unix)]
    File::open(parent)?.sync_all()?;
    Ok(())
}

pub fn save_checkpoint(path: impl AsRef<Path>, simulation: &Simulation) -> anyhow::Result<()> {
    simulation.validate()?;
    atomic_json(
        path.as_ref(),
        &BorrowedCheckpoint {
            schema_version: CHECKPOINT_SCHEMA,
            model_version: MODEL_VERSION,
            rng_version: crate::RNG_VERSION,
            simulation,
        },
        CHECKPOINT_BYTES,
    )
}

pub fn load_checkpoint(path: impl AsRef<Path>) -> anyhow::Result<Simulation> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    anyhow::ensure!(
        metadata.is_file() && metadata.len() <= CHECKPOINT_BYTES,
        "checkpoint must be a regular file at most 128 MiB"
    );
    let mut reader = BufReader::new(file.take(CHECKPOINT_BYTES + 1));
    let envelope: CheckpointEnvelope = serde_json::from_reader(&mut reader)?;
    anyhow::ensure!(
        reader.get_ref().limit() > 0,
        "checkpoint grew beyond its byte budget"
    );
    anyhow::ensure!(
        envelope.schema_version == CHECKPOINT_SCHEMA,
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
    atomic_json(path.as_ref(), archive, ARCHIVE_BYTES)
}

pub fn save_study(path: impl AsRef<Path>, archive: &crate::study::Archive) -> anyhow::Result<()> {
    atomic_json(path.as_ref(), archive, STUDY_BYTES)
}

pub fn save_chorus(path: impl AsRef<Path>, archive: &crate::chorus::Archive) -> anyhow::Result<()> {
    atomic_json(path.as_ref(), archive, STUDY_BYTES)
}

pub fn save_chorus_sensitivity(
    path: impl AsRef<Path>,
    archive: &crate::chorus_sensitivity::Archive,
) -> anyhow::Result<()> {
    write_json(path.as_ref(), archive, STUDY_BYTES, false)
}

pub fn save_chorus_ridge(
    path: impl AsRef<Path>,
    archive: &crate::chorus_ridge::Archive,
) -> anyhow::Result<()> {
    write_json(path.as_ref(), archive, STUDY_BYTES, false)
}

pub fn read_study_bytes(path: impl AsRef<Path>) -> anyhow::Result<Vec<u8>> {
    let file = File::open(path)?;
    let metadata = file.metadata()?;
    anyhow::ensure!(
        metadata.is_file() && metadata.len() <= STUDY_BYTES,
        "study archive must be a regular file at most 64 MiB"
    );
    let mut bytes = Vec::new();
    file.take(STUDY_BYTES + 1).read_to_end(&mut bytes)?;
    anyhow::ensure!(
        bytes.len() as u64 <= STUDY_BYTES,
        "study archive grew beyond its byte budget"
    );
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{FACTORIAL_ARMS, RunConfig};
    use tempfile::tempdir;

    #[test]
    fn oversized_study_is_rejected_before_deserialization() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("oversized-study.json");
        File::create(&path)
            .unwrap()
            .set_len(STUDY_BYTES + 1)
            .unwrap();
        assert!(
            read_study_bytes(path)
                .unwrap_err()
                .to_string()
                .contains("64 MiB")
        );
    }

    #[test]
    fn failed_bounded_write_does_not_replace_existing_checkpoint_or_sibling() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("checkpoint.json");
        let sibling = dir.path().join("checkpoint.tmp");
        fs::write(&path, "old evidence").unwrap();
        fs::write(&sibling, "unrelated temporary file").unwrap();
        assert!(atomic_json(&path, &"cannot fit", 4).is_err());
        assert_eq!(fs::read_to_string(path).unwrap(), "old evidence");
        assert_eq!(
            fs::read_to_string(sibling).unwrap(),
            "unrelated temporary file"
        );
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
    }

    #[test]
    fn oversized_checkpoint_is_rejected_before_deserialization() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("oversized.json");
        File::create(&path)
            .unwrap()
            .set_len(CHECKPOINT_BYTES + 1)
            .unwrap();
        assert!(
            load_checkpoint(path)
                .unwrap_err()
                .to_string()
                .contains("128 MiB")
        );
    }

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

const COGNITIVE_CHECKPOINT_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CognitiveCheckpoint {
    schema_version: u32,
    model_version: String,
    rng_version: String,
    lab: crate::noctilucent::Lab,
}

#[derive(Serialize)]
struct BorrowedCognitiveCheckpoint<'a> {
    schema_version: u32,
    model_version: &'static str,
    rng_version: &'static str,
    lab: &'a crate::noctilucent::Lab,
}

pub fn save_cognitive(path: impl AsRef<Path>, lab: &crate::noctilucent::Lab) -> anyhow::Result<()> {
    lab.validate()?;
    atomic_json(
        path.as_ref(),
        &BorrowedCognitiveCheckpoint {
            schema_version: 1,
            model_version: crate::noctilucent::MODEL,
            rng_version: crate::RNG_VERSION,
            lab,
        },
        COGNITIVE_CHECKPOINT_BYTES,
    )
}

pub fn load_cognitive(path: impl AsRef<Path>) -> anyhow::Result<crate::noctilucent::Lab> {
    let file = File::open(path)?;
    anyhow::ensure!(
        file.metadata()?.is_file() && file.metadata()?.len() <= COGNITIVE_CHECKPOINT_BYTES,
        "cognitive checkpoint must be a regular file at most 512 MiB"
    );
    let mut reader = BufReader::new(file.take(COGNITIVE_CHECKPOINT_BYTES + 1));
    let envelope: CognitiveCheckpoint = serde_json::from_reader(&mut reader)?;
    anyhow::ensure!(
        reader.get_ref().limit() > 0
            && envelope.schema_version == 1
            && envelope.model_version == crate::noctilucent::MODEL
            && envelope.rng_version == crate::RNG_VERSION,
        "unsupported cognitive checkpoint version; no implicit migration"
    );
    envelope.lab.validate()?;
    Ok(envelope.lab)
}

pub fn save_cognitive_study(
    path: impl AsRef<Path>,
    study: &crate::cognitive_study::Archive,
) -> anyhow::Result<()> {
    write_json(path.as_ref(), study, STUDY_BYTES, false)
}

#[cfg(test)]
mod cognitive_tests {
    use super::*;
    #[test]
    fn cognitive_continuation_is_exact_and_wrong_model_or_malformed_state_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("cognitive.json");
        let mut lab = crate::noctilucent::Lab::new(
            crate::model::RunConfig {
                population: 8,
                ..Default::default()
            },
            Default::default(),
        )
        .unwrap();
        for _ in 0..24 {
            lab.step();
        }
        save_cognitive(&p, &lab).unwrap();
        assert!(load_checkpoint(&p).is_err());
        let mut split = load_cognitive(&p).unwrap();
        for _ in 0..24 {
            lab.step();
            split.step();
        }
        let expected = serde_json::to_vec(&lab).unwrap();
        let actual = serde_json::to_vec(&split).unwrap();
        let first = expected.iter().zip(&actual).position(|(a, b)| a != b);
        assert!(
            expected == actual,
            "cognitive continuation differs at byte {first:?}"
        );
        let mut json: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
        json["model_version"] = "oneiric-model-ouroboros-1".into();
        std::fs::write(&p, serde_json::to_vec(&json).unwrap()).unwrap();
        assert!(load_cognitive(&p).is_err());
        split.brains.values_mut().next().unwrap().weights[0][0] = 20.0;
        assert!(save_cognitive(&p, &split).is_err());
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&std::fs::read(&p).unwrap()).unwrap(),
            json
        );
    }
}

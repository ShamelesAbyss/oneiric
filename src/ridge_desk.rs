//! Bounded native replay worker; holds only a compact verified report in the UI.
use crate::{
    chorus_ridge::{self, Effect},
    persistence,
};
use anyhow::{Context, Result};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver},
};

#[derive(Serialize)]
pub struct Report {
    pub paired_rosters: usize,
    pub blocks: Vec<Effect>,
    pub positive: usize,
    pub negative: usize,
    pub ties: usize,
    pub mean: f64,
    pub one_sided_exact_sign_p: f64,
}

pub type Job = Receiver<Result<Report, String>>;

/// Use one bounded worker thread for filesystem read and replay, plus one
/// dedicated Rayon worker, so the observatory's simulation stays independent.
pub fn start(path: PathBuf) -> Result<Job> {
    let (tx, rx) = mpsc::sync_channel(1);
    std::thread::Builder::new()
        .name("ridge-evidence".into())
        .spawn(move || {
            let verify = || -> Result<Report> {
                let info = std::fs::metadata(&path).context("locate ridge archive")?;
                anyhow::ensure!(info.is_file(), "ridge archive must be a regular file");
                let bytes = persistence::read_study_bytes(&path).context("read ridge archive")?;
                let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build()?;
                pool.install(|| {
                    chorus_ridge::audit(&bytes).map(|verified| verified.into_desk_report())
                })
            };
            let _ = tx.send(verify().map_err(|e| format!("{e:#}")));
        })
        .context("start Ridge Evidence worker")?;
    Ok(rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, time::Duration};

    #[test]
    fn worker_replays_real_evidence_and_rejects_changed_or_missing_input() {
        let root = tempfile::tempdir().unwrap();
        let exact = root.path().join("ridge.json");
        let archive = chorus_ridge::run().unwrap();
        let expected = archive.mean_bank_minus_ridge;
        fs::write(&exact, serde_json::to_vec_pretty(&archive).unwrap()).unwrap();
        let report = start(exact.clone())
            .unwrap()
            .recv_timeout(Duration::from_secs(30))
            .unwrap()
            .unwrap();
        assert_eq!(
            (
                report.blocks.len(),
                report.paired_rosters,
                report.positive,
                report.negative
            ),
            (16, 433, 8, 8)
        );
        assert_eq!(report.mean, expected);
        let mut tampered = archive;
        tampered.negative = 7;
        fs::write(&exact, serde_json::to_vec_pretty(&tampered).unwrap()).unwrap();
        assert!(
            start(exact)
                .unwrap()
                .recv_timeout(Duration::from_secs(30))
                .unwrap()
                .is_err()
        );
        assert!(
            start(root.path().join("does-not-exist"))
                .unwrap()
                .recv_timeout(Duration::from_secs(30))
                .unwrap()
                .is_err()
        );
    }
}

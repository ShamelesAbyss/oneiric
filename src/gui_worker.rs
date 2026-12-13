use crate::{
    collective::{self, SharedMode},
    counterfactual::{DreamMode, Scene},
    model::{
        DreamNode, LineageRecord, Organism, RunConfig, SharedDreamSession, SimStats,
        TelemetryPoint, Treatment,
    },
    nested::{self, NestMode},
    persistence,
    sim::Simulation,
    world::World,
};
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, SyncSender, TryRecvError},
};

/// A detached, read-only view. Only the focused organism's episodic records are copied.
pub(crate) struct Snapshot {
    pub config: RunConfig,
    pub treatment: Treatment,
    pub tick: u64,
    pub world: World,
    pub population: Vec<Organism>,
    pub memory_count: usize,
    pub recent_dreamers: Vec<u64>,
    pub stats: SimStats,
    pub telemetry: Vec<TelemetryPoint>,
    pub dream_history: Vec<DreamNode>,
    pub executable_scene: Option<Scene>,
    pub collective_scene: Option<collective::Scene>,
    pub nested_trial: Option<nested::Trial>,
    pub shared_dream_history: Vec<SharedDreamSession>,
    pub genealogy: Vec<LineageRecord>,
    pub omitted_lineage_records: u64,
    pub focus: Option<u64>,
}

impl Snapshot {
    fn capture(sim: &Simulation, focus: Option<u64>) -> Self {
        let (dream_history, shared_dream_history) = if let Some(id) = focus {
            let mut solo: Vec<_> = sim
                .dream_history
                .iter()
                .rev()
                .filter(|node| node.organism_id == id)
                .take(500)
                .cloned()
                .collect();
            let mut shared: Vec<_> = sim
                .shared_dream_history
                .iter()
                .rev()
                .filter(|session| session.participant_ids.contains(&id))
                .take(16)
                .cloned()
                .collect();
            solo.reverse();
            shared.reverse();
            (solo, shared)
        } else {
            (Vec::new(), Vec::new())
        };
        let first = sim.tick.saturating_sub(2);
        let mut recent_dreamers: Vec<u64> = sim
            .dream_history
            .iter()
            .rev()
            .take_while(|n| n.tick >= first)
            .map(|n| n.organism_id)
            .collect();
        recent_dreamers.extend(
            sim.executable_dream_history
                .iter()
                .rev()
                .take_while(|s| s.tick >= first)
                .map(|s| s.organism_id),
        );
        recent_dreamers.extend(
            sim.shared_dream_history
                .iter()
                .rev()
                .take_while(|s| s.tick >= first)
                .flat_map(|s| s.participant_ids.iter().copied()),
        );
        recent_dreamers.sort_unstable();
        recent_dreamers.dedup();
        Self {
            config: sim.config.clone(),
            treatment: sim.treatment,
            tick: sim.tick,
            world: sim.world.clone(),
            population: sim
                .population
                .iter()
                .map(|o| Organism {
                    id: o.id,
                    parent_id: o.parent_id,
                    x: o.x,
                    y: o.y,
                    energy: o.energy,
                    age: o.age,
                    genome: o.genome,
                    memories: if focus == Some(o.id) {
                        o.memories.clone()
                    } else {
                        Default::default()
                    },
                    q_values: o.q_values,
                    last_action: o.last_action,
                    waking_action_counts: o.waking_action_counts,
                    food_collected: o.food_collected,
                    threats_encountered: o.threats_encountered,
                })
                .collect(),
            memory_count: sim.population.iter().map(|o| o.memories.len()).sum(),
            recent_dreamers,
            stats: sim.stats.clone(),
            telemetry: sim.telemetry.clone(),
            dream_history,
            executable_scene: focus.and_then(|id| {
                sim.executable_dream_history
                    .iter()
                    .rev()
                    .find(|s| s.organism_id == id)
                    .cloned()
            }),
            shared_dream_history,
            collective_scene: focus.and_then(|id| {
                sim.collective_history
                    .iter()
                    .rev()
                    .find(|s| s.participants.iter().any(|p| p.id == id))
                    .cloned()
            }),
            nested_trial: focus.and_then(|id| {
                sim.nested_history
                    .iter()
                    .rev()
                    .find(|trial| trial.organism_id == id)
                    .cloned()
            }),
            genealogy: sim.genealogy.clone(),
            omitted_lineage_records: sim.omitted_lineage_records(),
            focus,
        }
    }

    pub fn omitted_lineage_records(&self) -> u64 {
        self.omitted_lineage_records
    }
}

pub(crate) enum Command {
    Advance(u8),
    Inspect,
    Reset {
        seed: u64,
        treatment: Treatment,
        dream_mode: DreamMode,
        shared_mode: SharedMode,
        nest_mode: NestMode,
    },
    Save(PathBuf),
    Load(PathBuf),
}

pub(crate) struct Reply {
    pub snapshot: Snapshot,
    pub notice: Option<String>,
    pub replaced_world: bool,
}

/// One command and one reply at a time. The paint thread never waits for either.
pub(crate) struct Worker {
    tx: SyncSender<(Command, Option<u64>)>,
    rx: Receiver<Reply>,
    busy: bool,
}

impl Worker {
    pub fn spawn(mut sim: Simulation) -> std::io::Result<(Self, Snapshot)> {
        let initial = Snapshot::capture(&sim, None);
        let (tx, commands) = mpsc::sync_channel(1);
        let (replies, rx) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("oneiric-observatory".into())
            .spawn(move || {
                while let Ok((command, mut focus)) = commands.recv() {
                    let mut replaced_world = false;
                    let notice = match command {
                        Command::Advance(ticks) => {
                            for _ in 0..ticks.min(4) {
                                sim.step();
                            }
                            None
                        }
                        Command::Inspect => None,
                        Command::Reset {
                            seed,
                            treatment,
                            dream_mode,
                            shared_mode,
                            nest_mode,
                        } => {
                            let mut config = sim.config.clone();
                            config.seed = seed;
                            config.dream_mode = dream_mode;
                            config.shared_mode = shared_mode;
                            config.nest_mode = nest_mode;
                            Some(match Simulation::new(config, treatment) {
                                Ok(replacement) => {
                                    sim = replacement;
                                    focus = None;
                                    replaced_world = true;
                                    format!("New run · seed {seed} · {}", treatment.code())
                                }
                                Err(error) => format!("Reset failed: {error}"),
                            })
                        }
                        Command::Save(path) => {
                            Some(match persistence::save_checkpoint(&path, &sim) {
                                Ok(()) => format!("Checkpoint saved · {}", path.display()),
                                Err(error) => format!("Save failed: {error}"),
                            })
                        }
                        Command::Load(path) => Some(match persistence::load_checkpoint(path) {
                            Ok(loaded) => {
                                sim = loaded;
                                focus = None;
                                replaced_world = true;
                                format!("Checkpoint loaded · tick {}", sim.tick)
                            }
                            Err(error) => format!("Load failed: {error}"),
                        }),
                    };
                    let snapshot = Snapshot::capture(&sim, focus);
                    if replies
                        .send(Reply {
                            snapshot,
                            notice,
                            replaced_world,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })?;
        Ok((
            Self {
                tx,
                rx,
                busy: false,
            },
            initial,
        ))
    }

    pub fn busy(&self) -> bool {
        self.busy
    }

    /// Return false if a command is pending or the worker is unavailable.
    pub fn submit(&mut self, command: Command, focus: Option<u64>) -> bool {
        if self.busy || self.tx.try_send((command, focus)).is_err() {
            return false;
        }
        self.busy = true;
        true
    }

    pub fn try_reply(&mut self) -> Result<Option<Reply>, TryRecvError> {
        match self.rx.try_recv() {
            Ok(value) => {
                self.busy = false;
                Ok(Some(value))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(error) => {
                self.busy = false;
                Err(error)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FACTORIAL_ARMS;
    use std::time::Duration;

    fn await_reply(worker: &mut Worker) -> Reply {
        let reply = worker.rx.recv_timeout(Duration::from_secs(15)).unwrap();
        worker.busy = false;
        reply
    }

    #[test]
    fn recent_dream_marks_come_from_recorded_events() {
        let config = RunConfig {
            population: 12,
            dream_interval: 4,
            ..Default::default()
        };
        let mut sim = Simulation::new(config, FACTORIAL_ARMS[7]).unwrap();
        for _ in 0..4 {
            sim.step();
        }
        let active = Snapshot::capture(&sim, None);
        assert!(!active.recent_dreamers.is_empty());
        for id in active.recent_dreamers {
            assert!(
                sim.dream_history
                    .iter()
                    .any(|node| node.organism_id == id && node.tick == sim.tick)
            );
        }
        for _ in 0..3 {
            sim.step();
        }
        assert!(Snapshot::capture(&sim, None).recent_dreamers.is_empty());
    }

    #[test]
    fn ordered_commands_keep_snapshots_bounded_and_checkpoints_exact() {
        let config = RunConfig {
            population: 12,
            ..Default::default()
        };
        let mut expected = Simulation::new(config.clone(), FACTORIAL_ARMS[7]).unwrap();
        let (mut worker, initial) =
            Worker::spawn(Simulation::new(config, FACTORIAL_ARMS[7]).unwrap()).unwrap();
        assert_eq!(initial.tick, 0);
        assert!(worker.submit(Command::Advance(4), Some(0)));
        assert!(!worker.submit(Command::Advance(4), None));
        let first = await_reply(&mut worker).snapshot;
        assert_eq!(initial.tick, 0);
        assert_eq!(first.tick, 4);
        assert_eq!(first.focus, Some(0));
        assert!(
            first
                .population
                .iter()
                .filter(|o| o.id != 0)
                .all(|o| o.memories.is_empty())
        );
        for _ in 0..4 {
            expected.step();
        }
        assert_eq!(first.world.food, expected.world.food);
        assert_eq!(first.memory_count, expected.snapshot_counts().1);
        assert!(!first.population[0].memories.is_empty());

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("worker.json");
        assert!(worker.submit(Command::Save(path.clone()), None));
        assert!(await_reply(&mut worker).notice.unwrap().contains("saved"));
        let saved = persistence::load_checkpoint(&path).unwrap();
        assert_eq!(
            serde_json::to_vec(&expected).unwrap(),
            serde_json::to_vec(&saved).unwrap()
        );
        assert!(worker.submit(
            Command::Reset {
                seed: 777,
                treatment: FACTORIAL_ARMS[0],
                dream_mode: DreamMode::Neutral,
                shared_mode: SharedMode::SharedHabitat,
                nest_mode: NestMode::FlatControl,
            },
            None
        ));
        let reset = await_reply(&mut worker);
        assert!(reset.replaced_world);
        assert_eq!(reset.snapshot.config.seed, 777);
        assert_eq!(reset.snapshot.tick, 0);
        assert_eq!(reset.snapshot.config.dream_mode, DreamMode::Neutral);
        assert_eq!(reset.snapshot.config.shared_mode, SharedMode::SharedHabitat);
        assert_eq!(reset.snapshot.config.nest_mode, NestMode::FlatControl);
        assert!(worker.submit(Command::Load(path), None));
        let loaded = await_reply(&mut worker);
        assert!(loaded.replaced_world);
        assert_eq!(loaded.snapshot.tick, 4);
        assert_eq!(loaded.snapshot.world.food, expected.world.food);
    }
}

use anyhow::Context;
use clap::{Parser, Subcommand};
use oneiric::experiment;
use oneiric::model::{FACTORIAL_ARMS, RunConfig};
use oneiric::observatory;
use oneiric::persistence;
use oneiric::sim::Simulation;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "oneiric",
    version,
    about = "ONEIRIC · Experimental Artificial Dream Architecture"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run or resume a separately versioned, headless cognitive ecosystem.
    Cognitive {
        #[arg(long)]
        input: Option<PathBuf>,
        #[arg(long, default_value = "oneiric-cognitive.json")]
        output: PathBuf,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        population: Option<usize>,
        #[arg(long, default_value_t = 96, value_parser=clap::value_parser!(u64).range(0..=100000))]
        ticks: u64,
        #[arg(long, value_enum)]
        memory: Option<oneiric::noctilucent::MemoryMode>,
        #[arg(long, value_enum)]
        controller: Option<oneiric::noctilucent::Controller>,
        #[arg(long)]
        frozen: bool,
    },
    /// Run the prespecified yoked acquisition and frozen held-out cognitive study.
    CognitiveStudy {
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 12)]
        blocks: u8,
        #[arg(long, default_value_t = 12)]
        founders: usize,
        #[arg(long, default_value_t = 96)]
        training_ticks: u64,
    },
    /// Independently regenerate a cognitive study and reject changed evidence.
    AuditCognitiveStudy {
        #[arg(long)]
        input: PathBuf,
    },
    /// Print exact recorded cognitive state for one organism (no simulation advancement).
    InspectCognition {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        organism: u64,
    },
    /// Open a disposable ecosystem with explicit native display and measurement controls.
    Observe(oneiric::observe_profile::Options),
    /// Run a matched-seed 32-arm treatment experiment without opening a window.
    Run {
        #[arg(long, default_value_t = 44_041)]
        seed: u64,
        #[arg(long, default_value_t = 1_000)]
        ticks: u64,
        #[arg(long, default_value_t = 64)]
        population: usize,
        #[arg(long, default_value_t = 48)]
        width: u16,
        #[arg(long, default_value_t = 48)]
        height: u16,
        #[arg(long, default_value_t = 1)]
        replicates: u32,
        #[arg(long, value_enum, default_value = "replay")]
        dream_mode: oneiric::counterfactual::DreamMode,
        #[arg(long, value_enum, default_value = "replay")]
        shared_mode: oneiric::collective::SharedMode,
        #[arg(long, value_enum, default_value = "off")]
        nest_mode: oneiric::nested::NestMode,
        #[arg(long, default_value_t = 24)]
        nest_budget: u8,
        #[arg(long, default_value_t = 3)]
        nest_depth: u8,
        #[arg(long, default_value = "oneiric_experiment.json")]
        output: PathBuf,
        #[arg(long, default_value = "oneiric_population.svg")]
        svg: PathBuf,
    },
    /// Run a paired nested-dream study with independent held-out habitats.
    Study {
        #[arg(long, default_value_t = 44_041)]
        seed: u64,
        #[arg(long, default_value_t = 12)]
        replicates: u8,
        #[arg(long, default_value_t = 16)]
        founders: usize,
        #[arg(long, default_value_t = 96)]
        training_ticks: u64,
        #[arg(long, default_value_t = 24)]
        nested_budget: u8,
        #[arg(long, default_value_t = 3)]
        nested_depth: u8,
        #[arg(long, default_value = "oneiric_study.json")]
        output: PathBuf,
    },
    /// Check a Yoked Chorus archive and optionally create an offline SVG.
    AuditChorus {
        #[arg(long)]
        input: PathBuf,
        /// Independently rerun the study and compare canonical archive bytes.
        #[arg(long)]
        replay: bool,
        #[arg(long)]
        svg: Option<PathBuf>,
    },
    /// Compare shared dream habitats with partitioned rooms and direct exchange.
    Chorus {
        #[arg(long, default_value_t = 44_041)]
        seed: u64,
        #[arg(long, default_value_t = 12)]
        blocks: u8,
        #[arg(long, default_value = "oneiric_chorus.json")]
        output: PathBuf,
    },
    /// Probe the same Chorus arms under three prespecified resource and hazard layouts.
    ChorusSensitivity {
        #[arg(long, default_value_t = 44_041)]
        seed: u64,
        #[arg(long, default_value_t = 12)]
        blocks: u8,
        #[arg(long)]
        output: PathBuf,
    },
    /// Re-run the layout protocol and require identical archive bytes.
    AuditChorusSensitivity {
        #[arg(long)]
        input: PathBuf,
    },
    /// Test the fixed fresh-seed bank-minus-ridge directional prediction.
    ChorusRidge {
        #[arg(long)]
        output: PathBuf,
    },
    /// Re-run the fixed ridge experiment and require identical archive bytes.
    AuditChorusRidge {
        #[arg(long)]
        input: PathBuf,
        /// Write an offline comparison chart only after a successful audit.
        #[arg(long)]
        svg: Option<PathBuf>,
        /// Export one CSV row per independent seed block.
        #[arg(long)]
        seed_csv: Option<PathBuf>,
        /// Export paired roster diagnostics, not independent replicate observations.
        #[arg(long)]
        roster_csv: Option<PathBuf>,
    },
    /// Open the desktop with its read-only Ridge Evidence panel and replay an archive.
    OpenRidgeDesk {
        #[arg(long)]
        input: PathBuf,
    },
    /// Exercise the native Ridge Evidence desk worker without opening a window.
    RidgeDeskCheck {
        #[arg(long)]
        input: PathBuf,
    },
    /// Audit a paired study archive without changing it.
    AuditStudy {
        #[arg(long)]
        input: PathBuf,
        /// Independently rerun the study and require canonical bytes to match.
        #[arg(long)]
        replay: bool,
    },
    /// Resume a checkpoint for an exact number of ticks, then atomically save it.
    Resume {
        #[arg(long)]
        input: PathBuf,
        #[arg(long, default_value_t = 500)]
        ticks: u64,
        #[arg(long, default_value = "oneiric_checkpoint.json")]
        output: PathBuf,
    },
    /// Create an initial checkpoint for a selected treatment.
    Init {
        #[arg(long, default_value_t = 44_041)]
        seed: u64,
        #[arg(long, default_value_t = 64)]
        population: usize,
        #[arg(long, default_value = "dream-exchange-learning")]
        treatment: String,
        #[arg(long, default_value = "oneiric_checkpoint.json")]
        output: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    match Cli::parse().command {
        None => oneiric::gui::launch(),
        Some(Command::Cognitive {
            input,
            output,
            seed,
            population,
            ticks,
            memory,
            controller,
            frozen,
        }) => {
            anyhow::ensure!(
                input.is_none()
                    || (seed.is_none()
                        && population.is_none()
                        && memory.is_none()
                        && controller.is_none()
                        && !frozen),
                "resume uses persisted configuration; start a new checkpoint to change cognitive treatments"
            );
            let mut lab = if let Some(path) = input {
                persistence::load_cognitive(path)?
            } else {
                oneiric::noctilucent::Lab::new(
                    RunConfig {
                        seed: seed.unwrap_or(44041),
                        population: population.unwrap_or(64),
                        ..Default::default()
                    },
                    oneiric::noctilucent::Config {
                        memory: memory.unwrap_or(oneiric::noctilucent::MemoryMode::Hierarchical),
                        controller: controller
                            .unwrap_or(oneiric::noctilucent::Controller::Contextual),
                        plasticity: !frozen,
                        ..Default::default()
                    },
                )?
            };
            for _ in 0..ticks {
                lab.step();
            }
            persistence::save_cognitive(&output, &lab)?;
            println!(
                "{} · tick {} · living {}",
                oneiric::noctilucent::MODEL,
                lab.core.tick,
                lab.core.population.len()
            );
            Ok(())
        }
        Some(Command::CognitiveStudy {
            output,
            blocks,
            founders,
            training_ticks,
        }) => {
            let a = oneiric::cognitive_study::run(blocks, founders, training_ticks)?;
            persistence::save_cognitive_study(output, &a)?;
            for c in &a.contrasts {
                println!(
                    "{}: mean {:+.6}, 95% seed-block bootstrap [{:+.6}, {:+.6}]",
                    c.name, c.mean, c.ci95[0], c.ci95[1]
                );
            }
            Ok(())
        }
        Some(Command::AuditCognitiveStudy { input }) => {
            let bytes = persistence::read_study_bytes(input)?;
            oneiric::cognitive_study::audit(&bytes)?;
            println!("Exact cognitive study replay verified");
            Ok(())
        }
        Some(Command::InspectCognition { input, organism }) => {
            let lab = persistence::load_cognitive(input)?;
            let brain = lab
                .brains
                .get(&organism)
                .context("organism is not living in this cognitive checkpoint")?;
            println!("{}", serde_json::to_string_pretty(brain)?);
            Ok(())
        }
        Some(Command::Observe(options)) => oneiric::gui::observe(options),
        Some(Command::Run {
            seed,
            ticks,
            population,
            width,
            height,
            replicates,
            dream_mode,
            shared_mode,
            nest_mode,
            nest_budget,
            nest_depth,
            output,
            svg,
        }) => {
            let config = RunConfig {
                seed,
                ticks,
                population,
                world_width: width,
                world_height: height,
                dream_mode,
                shared_mode,
                nest_mode,
                nest_budget,
                nest_depth,
                ..Default::default()
            };
            let archive = experiment::run_factorial(config, replicates)?;
            persistence::save_archive(&output, &archive).context("save experiment archive")?;
            let first = archive
                .replicates
                .first()
                .context("experiment returned no replicates")?;
            for arm in &first.arms {
                let o = &arm.outcome;
                println!(
                    "{:<48} n={:>4} survival={:.3} food/agent={:.2} threat/agent={:.2} replay-nodes={} dream-scenes={} consolidations={} exchange={} shared-groups={} interactive-rooms={} contested={} direct-dream-transfers={} nested-steps={} genome-bins={} work={} runtime={}us",
                    arm.code,
                    o.population_final,
                    o.survival_fraction,
                    o.food_per_initial_agent,
                    o.threat_events_per_initial_agent,
                    o.dream_nodes,
                    o.executable_scenes,
                    o.scene_consolidations,
                    o.transferred_memories,
                    o.shared_dream_sessions,
                    o.collective_scenes,
                    o.collective_contested_cells,
                    o.collective_trace_transfers,
                    o.nested_decisions,
                    o.genome_trait_bins,
                    o.deterministic_work_units,
                    o.runtime_micros
                );
            }
            std::fs::write(&svg, observatory::population_svg(&first.arms, 1200, 720))
                .context("write SVG plot")?;
            println!(
                "\nSaved archive: {}\nSaved observed population chart: {}",
                output.display(),
                svg.display()
            );
            println!(
                "Matched seeds; wall-clock runtime is instrumentation only. No consciousness claim is implied."
            );
            Ok(())
        }
        Some(Command::Study {
            seed,
            replicates,
            founders,
            training_ticks,
            nested_budget,
            nested_depth,
            output,
        }) => {
            let archive = oneiric::study::run(oneiric::study::StudyConfig {
                seed,
                replicates,
                founders,
                training_ticks,
                nested_budget,
                nested_depth,
            })?;
            persistence::save_study(&output, &archive).context("save paired study archive")?;
            for row in &archive.contrasts {
                let [lo, hi] = row.percentile_bootstrap_95;
                println!(
                    "{}: Δ {:+.5}, exploratory 95% [{:+.5}, {:+.5}], {} seed blocks",
                    row.name,
                    row.mean_difference,
                    lo,
                    hi,
                    row.by_seed.len()
                );
            }
            println!("Saved deterministic study: {}", output.display());
            Ok(())
        }
        Some(Command::AuditChorus { input, replay, svg }) => {
            let bytes = persistence::read_study_bytes(&input).context("read chorus archive")?;
            let archive: oneiric::chorus::Archive =
                serde_json::from_slice(&bytes).context("parse chorus archive")?;
            let verified = oneiric::chorus_observatory::audit(&archive)?;
            if replay {
                let reproduced = oneiric::chorus::run(archive.seed, verified.seed_blocks as u8)?;
                anyhow::ensure!(
                    serde_json::to_vec_pretty(&reproduced)? == bytes,
                    "independent replay did not reproduce the canonical chorus archive bytes"
                );
            }
            if let Some(path) = svg {
                use std::io::Write;
                let parent = path
                    .parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(std::path::Path::new("."));
                let mut file = tempfile::NamedTempFile::new_in(parent)?;
                file.write_all(verified.svg().as_bytes())?;
                file.as_file().sync_all()?;
                file.persist_noclobber(&path)
                    .context("save SVG without replacing an existing file")?;
                println!("Saved audit chart: {}", path.display());
            }
            println!(
                "Audited {} seed blocks, {} matched groups, {} decisions per arm. {}",
                verified.seed_blocks,
                verified.groups,
                verified.decisions_per_arm,
                if replay {
                    "Independent replay matched byte-for-byte."
                } else {
                    "Independent replay not requested."
                }
            );
            Ok(())
        }
        Some(Command::Chorus {
            seed,
            blocks,
            output,
        }) => {
            let archive = oneiric::chorus::run(seed, blocks)?;
            persistence::save_chorus(&output, &archive).context("save matched-group archive")?;
            for contrast in &archive.contrasts {
                let [lo, hi] = contrast.bootstrap_95;
                println!(
                    "{}: mean {:+.6}, exploratory 95% [{:+.6}, {:+.6}]",
                    contrast.name, contrast.mean, lo, hi
                );
            }
            println!(
                "Saved {} seed blocks to {}",
                archive.blocks.len(),
                output.display()
            );
            Ok(())
        }
        Some(Command::ChorusSensitivity {
            seed,
            blocks,
            output,
        }) => {
            let archive = oneiric::chorus_sensitivity::run(seed, blocks)?;
            persistence::save_chorus_sensitivity(&output, &archive)
                .context("save layout sensitivity archive")?;
            for context in &archive.contexts {
                for contrast in &context.contrasts {
                    let [low, high] = contrast.bootstrap_95;
                    println!(
                        "{:?}: {}: {:+.6}, exploratory 95% [{:+.6}, {:+.6}]",
                        context.layout, contrast.name, contrast.mean, low, high
                    );
                }
            }
            println!("Saved paired layout archive to {}", output.display());
            Ok(())
        }
        Some(Command::AuditChorusSensitivity { input }) => {
            let bytes = persistence::read_study_bytes(&input).context("read layout archive")?;
            oneiric::chorus_sensitivity::replay(&bytes)?;
            println!("Independent layout replay matched byte-for-byte.");
            Ok(())
        }
        Some(Command::ChorusRidge { output }) => {
            let archive = oneiric::chorus_ridge::run()?;
            persistence::save_chorus_ridge(&output, &archive)
                .context("save ridge confirmation archive")?;
            println!(
                "Bank minus ridge: mean {:+.6}; {} positive, {} negative, {} ties; one-sided sign p = {:.6}",
                archive.mean_bank_minus_ridge,
                archive.positive,
                archive.negative,
                archive.ties,
                archive.one_sided_exact_sign_p
            );
            println!(
                "Saved {} fresh seed blocks to {}",
                archive.blocks.len(),
                output.display()
            );
            Ok(())
        }
        Some(Command::AuditChorusRidge {
            input,
            svg,
            seed_csv,
            roster_csv,
        }) => {
            let bytes = persistence::read_study_bytes(&input).context("read ridge archive")?;
            let verified = oneiric::chorus_ridge::audit(&bytes)?;
            let write = |path: PathBuf, data: String| -> anyhow::Result<()> {
                let mut file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)
                    .with_context(|| format!("create {} without overwriting", path.display()))?;
                use std::io::Write;
                file.write_all(data.as_bytes())?;
                println!("Saved audited output to {}", path.display());
                Ok(())
            };
            if let Some(path) = svg {
                write(path, verified.svg())?;
            }
            if let Some(path) = seed_csv {
                write(path, verified.seed_csv())?;
            }
            if let Some(path) = roster_csv {
                write(path, verified.roster_csv())?;
            }
            println!("Independent ridge replay matched byte-for-byte.");
            Ok(())
        }
        Some(Command::OpenRidgeDesk { input }) => oneiric::gui::launch_with_ridge(Some(input)),
        Some(Command::RidgeDeskCheck { input }) => {
            let report = oneiric::ridge_desk::start(input)?
                .recv_timeout(std::time::Duration::from_secs(30))
                .context("wait for Ridge Evidence worker")?
                .map_err(anyhow::Error::msg)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        Some(Command::AuditStudy { input, replay }) => {
            let bytes = persistence::read_study_bytes(&input).context("read study archive")?;
            let archive: oneiric::study::Archive =
                serde_json::from_slice(&bytes).context("parse study archive")?;
            oneiric::study::audit(&archive).context("study archive is inconsistent")?;
            if replay {
                let reproduced = oneiric::study::run(archive.config.clone())?;
                anyhow::ensure!(
                    serde_json::to_vec_pretty(&reproduced)? == bytes,
                    "independent replay did not reproduce the canonical archive bytes"
                );
            }
            println!(
                "Study audit passed: {} paired seed blocks, {} contrasts. {}",
                archive.blocks.len(),
                archive.contrasts.len(),
                if replay {
                    "Independent replay matched byte-for-byte."
                } else {
                    "Internally consistent; independent replay not requested."
                }
            );
            Ok(())
        }
        Some(Command::Resume {
            input,
            ticks,
            output,
        }) => {
            let mut sim = persistence::load_checkpoint(&input).context("load checkpoint")?;
            anyhow::ensure!(
                ticks <= oneiric::model::MAX_TICKS - sim.tick,
                "resume would exceed the maximum cumulative tick count"
            );
            for _ in 0..ticks {
                sim.step();
            }
            persistence::save_checkpoint(&output, &sim).context("save resumed checkpoint")?;
            println!(
                "tick={} population={} food={} replay_nodes={} recursive_nodes={} dream_scenes={} consolidations={} exchanges={} shared_scenes={} saved={}",
                sim.tick,
                sim.population.len(),
                sim.stats.food_units,
                sim.stats.dream_nodes,
                sim.stats.recursive_nodes,
                sim.stats.executable_scenes,
                sim.stats.scene_consolidations,
                sim.stats.exchange_copies,
                sim.stats.shared_dream_sessions,
                output.display()
            );
            Ok(())
        }
        Some(Command::Init {
            seed,
            population,
            treatment,
            output,
        }) => {
            let selected = FACTORIAL_ARMS
                .iter()
                .find(|a| a.code() == treatment)
                .copied()
                .context("treatment must be one of the thirty-two treatment arm codes")?;
            let config = RunConfig {
                seed,
                population,
                ..Default::default()
            };
            let sim = Simulation::new(config, selected)?;
            persistence::save_checkpoint(&output, &sim)?;
            println!(
                "Initial checkpoint · {} · seed {} · population {} · {}",
                selected.code(),
                seed,
                population,
                output.display()
            );
            Ok(())
        }
    }
}

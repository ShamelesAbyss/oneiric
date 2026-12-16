use crate::aetherium::{self, Camera, Field, Quality};
use crate::collective::{self, SharedMode};
use crate::counterfactual::{self, Distortion, DreamMode, Scene};
use crate::experiment::{self, ExperimentArchive};
use crate::gui_worker::{Command as WorldCommand, Snapshot, Worker};
use crate::model::{FACTORIAL_ARMS, RunConfig, Treatment};
use crate::nested::{self, NestMode};
use crate::observatory;
use crate::rng::{DetRng, keyed_seed};
use crate::sim::Simulation;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::{
    Arc,
    mpsc::{self, Receiver},
};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Waking,
    Dreams,
    SharedDreams,
    Memory,
    Genealogy,
    Cognition,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Dimension {
    TwoD,
    ThreeD,
    Aetherium,
}

struct SoloView<'a> {
    title: String,
    subtitle: String,
    tiles: &'a [counterfactual::Tile],
    paths: [&'a counterfactual::Rollout; 2],
    footer: String,
}

pub fn launch() -> anyhow::Result<()> {
    launch_with_ridge(None)
}

pub fn launch_with_ridge(ridge: Option<std::path::PathBuf>) -> anyhow::Result<()> {
    launch_observatory(crate::observe_profile::Options::default(), ridge)
}

pub fn observe(options: crate::observe_profile::Options) -> anyhow::Result<()> {
    RunConfig {
        population: options.population,
        ..Default::default()
    }
    .validate()?;
    launch_observatory(options, None)
}

fn launch_observatory(
    observe: crate::observe_profile::Options,
    ridge: Option<std::path::PathBuf>,
) -> anyhow::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([observe.width as f32, observe.height as f32])
            .with_min_inner_size([1120.0, 760.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "ONEIRIC · Artificial Dream Architecture",
        options,
        Box::new(move |cc| {
            let mut app = OneiricApp::new(cc, &observe)?;
            if let Some(path) = ridge {
                app.ridge_path = path.to_string_lossy().into_owned();
                app.ridge_open = true;
                app.ridge_startup = true;
                app.start_ridge_replay(path);
            }
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}

struct OneiricApp {
    sim: Snapshot,
    worker: Worker,
    worker_available: bool,
    next_seed: u64,
    view: View,
    dimension: Dimension,
    running: bool,
    speed: f32,
    accumulator: f32,
    selected_id: Option<u64>,
    target_yaw: f32,
    yaw: f32,
    pitch: f32,
    zoom: f32,
    instance_budget: usize,
    aetherium_camera: Camera,
    aetherium_quality: Quality,
    field: Option<Arc<Field>>,
    field_revision: u64,
    field_packet_bytes: usize,
    motion: bool,
    clock: Instant,
    organism_motion: crate::creature::Motion,
    telemetry_metric: usize,
    habitat_layer: u8,
    memory_focus: Option<(u64, u64, u64)>,
    cognitive_options: crate::noctilucent::Config,
    collective_cursor: usize,
    layer_cursor: usize,
    render_ms: f32,
    fps: f32,
    recent_frame_ms: std::collections::VecDeque<f32>,
    recent_update_ms: std::collections::VecDeque<f32>,
    update_p95_ms: f32,
    cinema: bool,
    last_update: Instant,
    experiment_ticks: u64,
    experiment_rx: Option<Receiver<Result<ExperimentArchive, String>>>,
    experiment: Option<ExperimentArchive>,
    experiment_status: String,
    ridge_open: bool,
    ridge_startup: bool,
    ridge_path: String,
    ridge_job: Option<crate::ridge_desk::Job>,
    ridge_result: Option<crate::ridge_desk::Report>,
    ridge_status: String,
    path: String,
    notice: String,
    wgpu_active: bool,
    profile: Option<crate::observe_profile::Profile>,
}

impl OneiricApp {
    fn new(
        cc: &eframe::CreationContext<'_>,
        observe: &crate::observe_profile::Options,
    ) -> std::io::Result<Self> {
        if let Some(state) = cc.wgpu_render_state.as_ref() {
            aetherium::install(state);
        }
        let config = RunConfig {
            population: observe.population,
            ..Default::default()
        };
        let sim = Simulation::new(config, FACTORIAL_ARMS[7])
            .expect("default simulation configuration is valid");
        let (worker, sim) = if let Some(path) = &observe.cognitive_checkpoint {
            let lab = crate::persistence::load_cognitive(path).map_err(std::io::Error::other)?;
            Worker::spawn_cognitive(lab)?
        } else {
            Worker::spawn(sim)?
        };
        let wgpu_active = cc.wgpu_render_state.is_some();
        let profile = crate::observe_profile::Profile::new(
            observe.clone(),
            cc.wgpu_render_state.as_ref().map_or_else(
                || "unavailable".into(),
                |state| format!("{:?}", state.adapter.get_info()),
            ),
        );
        Ok(Self::from_worker(
            observe,
            worker,
            sim,
            wgpu_active,
            profile,
        ))
    }

    fn from_worker(
        observe: &crate::observe_profile::Options,
        worker: Worker,
        sim: Snapshot,
        wgpu_active: bool,
        profile: Option<crate::observe_profile::Profile>,
    ) -> Self {
        let cognitive = sim.cognition_config.is_some();
        let cognitive_options = sim.cognition_config.clone().unwrap_or_default();
        let selected_id = if cognitive { sim.focus } else { None };
        Self {
            next_seed: sim.config.seed,
            sim,
            worker,
            worker_available: true,
            view: if cognitive {
                View::Cognition
            } else {
                View::Waking
            },
            dimension: if wgpu_active {
                Dimension::Aetherium
            } else {
                Dimension::TwoD
            },
            running: observe.active,
            speed: 8.0,
            accumulator: 0.0,
            selected_id,
            target_yaw: 0.0,
            yaw: 0.0,
            pitch: 0.64,
            zoom: 1.0,
            instance_budget: 8192,
            aetherium_camera: Camera::default(),
            aetherium_quality: match observe.quality.as_str() {
                "low" => Quality::Low,
                "high" => Quality::High,
                _ => Quality::Balanced,
            },
            field: None,
            field_revision: 0,
            field_packet_bytes: 0,
            motion: !observe.no_motion,
            clock: Instant::now(),
            organism_motion: Default::default(),
            telemetry_metric: 0,
            habitat_layer: 0,
            memory_focus: None,
            cognitive_options,
            collective_cursor: counterfactual::HORIZON,
            layer_cursor: 0,
            render_ms: 0.0,
            fps: 0.0,
            recent_frame_ms: Default::default(),
            recent_update_ms: Default::default(),
            update_p95_ms: 0.0,
            cinema: false,
            last_update: Instant::now(),
            experiment_ticks: 600,
            experiment_rx: None,
            experiment: None,
            experiment_status: "No factorial run loaded".to_owned(),
            ridge_open: false,
            ridge_startup: false,
            ridge_path: "ridge-confirmation.json".to_owned(),
            ridge_job: None,
            ridge_result: None,
            ridge_status: "Choose a local Ridge Check archive.".into(),
            path: if cognitive {
                "oneiric-cognitive.json".into()
            } else {
                "oneiric_checkpoint.json".into()
            },
            notice: "Ready · deterministic seed 44041".to_owned(),
            wgpu_active,
            profile,
        }
    }

    fn submit(&mut self, command: WorldCommand) -> bool {
        self.worker_available && self.worker.submit(command, self.selected_id)
    }

    fn restart(
        &mut self,
        treatment: Treatment,
        dream_mode: DreamMode,
        shared_mode: SharedMode,
        nest_mode: NestMode,
    ) {
        if let Some(config) = self.sim.cognition_config.clone() {
            if self.submit(WorldCommand::Cognition {
                seed: self.next_seed,
                config,
            }) {
                self.running = false;
                self.accumulator = 0.0;
            }
            return;
        }
        if self.submit(WorldCommand::Reset {
            seed: self.next_seed,
            treatment,
            dream_mode,
            shared_mode,
            nest_mode: if dream_mode == DreamMode::Replay {
                NestMode::Off
            } else {
                nest_mode
            },
        }) {
            self.running = false;
            self.accumulator = 0.0;
        }
    }

    fn poll_worker(&mut self) {
        if !self.worker_available {
            return;
        }
        match self.worker.try_reply() {
            Ok(Some(reply)) => {
                let same_world = self.sim.tick == reply.snapshot.tick && !reply.replaced_world;
                if !same_world {
                    let ticks = reply.snapshot.tick.saturating_sub(self.sim.tick).max(1);
                    self.organism_motion.sync(
                        &reply.snapshot.population,
                        Vec2::new(
                            f32::from(reply.snapshot.world.width),
                            f32::from(reply.snapshot.world.height),
                        ),
                        ticks as f32 / self.speed.max(0.25),
                        reply.replaced_world,
                    );
                }
                self.sim = reply.snapshot;
                if !same_world {
                    self.field = None;
                }
                if let Some(notice) = reply.notice {
                    self.notice = notice;
                }
                if reply.replaced_world {
                    self.selected_id = self.sim.focus;
                    self.accumulator = 0.0;
                    self.next_seed = self.sim.config.seed;
                    self.layer_cursor = 0;
                }
                if self.sim.tick >= crate::model::MAX_TICKS {
                    self.running = false;
                }
            }
            Ok(None) => (),
            Err(_) => {
                self.worker_available = false;
                self.running = false;
                self.notice =
                    "Simulation worker disconnected; showing the last captured state.".into();
            }
        }
    }

    fn poll_experiment(&mut self) {
        if let Some(rx) = &self.experiment_rx {
            match rx.try_recv() {
                Ok(Ok(result)) => {
                    self.experiment_status =
                        format!("Completed · {} replicate(s)", result.replicates.len());
                    self.experiment = Some(result);
                    self.experiment_rx = None;
                }
                Ok(Err(e)) => {
                    self.experiment_status = format!("Failed: {e}");
                    self.experiment_rx = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.experiment_status = "Experiment worker disconnected".to_owned();
                    self.experiment_rx = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    fn launch_factorial(&mut self) {
        if self.experiment_rx.is_some() {
            return;
        }
        let mut cfg = self.sim.config.clone();
        cfg.ticks = self.experiment_ticks;
        let (tx, rx) = mpsc::channel();
        self.experiment_rx = Some(rx);
        self.experiment_status = format!("Running 32 matched-seed arms · {} ticks", cfg.ticks);
        std::thread::spawn(move || {
            let _ = tx.send(experiment::run_factorial(cfg, 1).map_err(|e| e.to_string()));
        });
    }

    fn theme(ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.window_fill = Color32::from_rgb(11, 12, 20);
        visuals.panel_fill = Color32::from_rgb(8, 9, 15);
        visuals.extreme_bg_color = Color32::from_rgb(5, 6, 10);
        visuals.faint_bg_color = Color32::from_rgb(17, 18, 29);
        visuals.override_text_color = Some(Color32::from_rgb(224, 222, 244));
        visuals.selection.bg_fill = Color32::from_rgb(92, 57, 180);
        visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(12, 13, 22);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(22, 21, 37);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(45, 31, 77);
        visuals.widgets.active.bg_fill = Color32::from_rgb(99, 59, 185);
        visuals.widgets.noninteractive.fg_stroke =
            Stroke::new(1.0_f32, Color32::from_rgb(154, 149, 183));
        visuals.window_corner_radius = egui::CornerRadius::same(8);
        ctx.set_visuals(visuals);
    }

    fn left_controls(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("oneiric_control_rail").resizable(false).exact_width(305.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt("control_scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(9.0);
            ui.label(egui::RichText::new("OBSERVATORY CONTROLS").size(11.0).strong().color(Color32::from_rgb(162, 137, 255)));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let ready = self.worker_available && !self.worker.busy();
                let can_advance = self.sim.tick < crate::model::MAX_TICKS;
                if ui.add_enabled(self.worker_available && can_advance, egui::Button::new(if self.running { "Ⅱ  PAUSE" } else { "▶  RUN" }).min_size(Vec2::new(85.0, 24.0))).clicked() {
                    self.running = !self.running;
                    self.accumulator = 0.0;
                }
                if ui.add_enabled(ready && can_advance, egui::Button::new("STEP")).clicked() { self.submit(WorldCommand::Advance(1)); }
                if ui.add_enabled(ready, egui::Button::new("RESET")).clicked() { self.restart(self.sim.treatment, self.sim.config.dream_mode, self.sim.config.shared_mode, self.sim.config.nest_mode); }
            });
            ui.add_space(6.0);
            instrument_row(ui, "Simulation tick", &format!("{:07}", self.sim.tick));
            instrument_row(ui, "Run seed", &self.sim.config.seed.to_string());
            ui.add(egui::Slider::new(&mut self.speed, 0.25..=60.0).logarithmic(true).text("ticks / s"));
            ui.add_space(10.0);
            ui.separator();
            ui.collapsing("Noctilucent · experimental cognition", |ui| {
                use crate::noctilucent::{MemoryMode,Controller};
                ui.small("Starts a new cohort. Save your current world first.");
                ui.horizontal(|ui| {ui.selectable_value(&mut self.cognitive_options.memory,MemoryMode::Legacy,"Original memory");
                    ui.selectable_value(&mut self.cognitive_options.memory,MemoryMode::Hierarchical,"Hierarchical");});
                ui.horizontal(|ui| {ui.selectable_value(&mut self.cognitive_options.controller,Controller::Global,"Global values");
                    ui.selectable_value(&mut self.cognitive_options.controller,Controller::Contextual,"Contextual");});
                ui.checkbox(&mut self.cognitive_options.plasticity,"Learn contextual parameters");
                if ui.add_enabled(!self.worker.busy(),egui::Button::new("NEW COGNITIVE COHORT")).clicked()
                    && self.submit(WorldCommand::Cognition {seed:self.next_seed,config:self.cognitive_options.clone()}) {
                        self.running=false;self.accumulator=0.0;
                    }
                if self.sim.cognition_config.is_some() && ui.button("INNER SANCTUM").clicked() {self.view=View::Cognition;}
                if ui.add_enabled(!self.worker.busy(),egui::Button::new("NEW LEGACY COHORT")).clicked()
                    && self.submit(WorldCommand::Reset {seed:self.next_seed,treatment:FACTORIAL_ARMS[7],
                        dream_mode:DreamMode::Replay,shared_mode:SharedMode::Replay,nest_mode:NestMode::Off}) {
                    self.running=false;self.accumulator=0.0;
                }
                ui.small("Adaptive sleep and branching dreams are not active in this model.");
            });
            ui.add_enabled_ui(self.sim.cognition_config.is_none(), |ui| {
            ui.collapsing("Legacy research conditions and experiments", |ui| {
            ui.label(egui::RichText::new("FACTORIAL CONDITIONS").size(11.0).strong().color(Color32::from_rgb(162, 137, 255)));
            let mut arm_idx = FACTORIAL_ARMS.iter().position(|a| a.code() == self.sim.treatment.code()).unwrap_or(7);
            ui.add_enabled_ui(self.worker_available && !self.worker.busy(), |ui| {
            egui::ComboBox::from_id_salt("arm_select").selected_text(self.sim.treatment.code())
                .width(275.0).show_ui(ui, |ui| {
                    for (i, arm) in FACTORIAL_ARMS.iter().enumerate() {
                        ui.selectable_value(&mut arm_idx, i, arm.code());
                    }
                });
            });
            if FACTORIAL_ARMS[arm_idx].code() != self.sim.treatment.code() {
                self.restart(FACTORIAL_ARMS[arm_idx], self.sim.config.dream_mode, self.sim.config.shared_mode, self.sim.config.nest_mode);
            }
            ui.horizontal_wrapped(|ui| {
                flag(ui, "DREAMS", self.sim.treatment.dreams);
                flag(ui, "EXCHANGE", self.sim.treatment.exchange);
                flag(ui, "LEARNING", self.sim.treatment.learning);
                flag(ui, "SHARED DREAMS", self.sim.treatment.shared_dreams);
                flag(ui, "TRACE STORAGE", self.sim.treatment.trace_storage);
            });
            ui.add_space(8.0);
            let mut dream_mode = self.sim.config.dream_mode;
            ui.add_enabled_ui(self.worker_available && !self.worker.busy(), |ui| {
                egui::ComboBox::from_id_salt("solo_dream_mode").selected_text(dream_mode_name(dream_mode)).show_ui(ui, |ui| {
                    for mode in [DreamMode::Replay, DreamMode::Neutral, DreamMode::Counterfactual] {
                        ui.selectable_value(&mut dream_mode, mode, dream_mode_name(mode));
                    }
                }).response.on_hover_text("Changing the solo dreaming engine starts a new cohort at the selected reset seed. Save first to keep this cohort.");
            });
            if dream_mode != self.sim.config.dream_mode {
                self.restart(self.sim.treatment, dream_mode, self.sim.config.shared_mode, self.sim.config.nest_mode);
            }
            ui.add_space(6.0);
            let mut shared_mode = self.sim.config.shared_mode;
            ui.add_enabled_ui(self.worker_available && !self.worker.busy(), |ui| {
                egui::ComboBox::from_id_salt("shared_dream_mode").selected_text(shared_mode_name(shared_mode))
                    .show_ui(ui, |ui| {
                        for mode in [SharedMode::Replay, SharedMode::SharedHabitat, SharedMode::IsolatedRooms, SharedMode::PartitionedRooms, SharedMode::ExchangeControl] {
                            ui.selectable_value(&mut shared_mode, mode, shared_mode_name(mode));
                        }
                    }).response.on_hover_text("Changing group mode starts a fresh cohort. Select a factorial arm with shared dreaming to run Phantasos.");
            });
            if shared_mode != self.sim.config.shared_mode {
                self.restart(self.sim.treatment, self.sim.config.dream_mode, shared_mode, self.sim.config.nest_mode);
            }
            let mut nest_mode = self.sim.config.nest_mode;
            ui.add_enabled_ui(self.worker_available && !self.worker.busy(), |ui| {
                egui::ComboBox::from_id_salt("nest_mode").selected_text(match nest_mode {
                    NestMode::Off => "Layers: off",
                    NestMode::FlatControl => "Layers: flat control",
                    NestMode::Recursive => "Layers: recursive",
                }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut nest_mode, NestMode::Off, "Layers: off");
                    ui.selectable_value(&mut nest_mode, NestMode::FlatControl, "Layers: flat control");
                    ui.selectable_value(&mut nest_mode, NestMode::Recursive, "Layers: recursive");
                }).response.on_hover_text("Changing layer mode starts a fresh cohort. Layers require executable solo dreams.");
            });
            if nest_mode != self.sim.config.nest_mode {
                let solo = if self.sim.config.dream_mode == DreamMode::Replay && nest_mode != NestMode::Off {
                    DreamMode::Counterfactual
                } else { self.sim.config.dream_mode };
                self.restart(self.sim.treatment, solo, self.sim.config.shared_mode, nest_mode);
            }
            if self.view == View::Dreams && let Some(trial) = &self.sim.nested_trial {
                self.layer_cursor = self.layer_cursor.min(trial.layers.len());
                ui.add(egui::Slider::new(&mut self.layer_cursor, 0..=trial.layers.len()).text("layer (0 = root)"));
            }
            if self.view == View::SharedDreams && self.sim.config.shared_mode != SharedMode::Replay {
                ui.add(egui::Slider::new(&mut self.collective_cursor, 0..=counterfactual::HORIZON).text("scene step"));
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new("EXPERIMENT SCALE").size(11.0).strong().color(Color32::from_rgb(162, 137, 255)));
            ui.add(egui::Slider::new(&mut self.experiment_ticks, 100..=5_000).text("ticks / arm"));
            if ui.add_enabled(self.experiment_rx.is_none(), egui::Button::new("RUN 32-ARM COMPARISON")).clicked() { self.launch_factorial(); }
            if ui.button("Ridge Evidence…").clicked() { self.ridge_open = true; }
            ui.label(egui::RichText::new(&self.experiment_status).size(10.5).color(Color32::from_rgb(164, 160, 187)));
            if let Some(exp) = &self.experiment
                && let Some(rep) = exp.replicates.first()
            {
                    egui::ScrollArea::vertical().max_height(142.0).show(ui, |ui| {
                        egui::Grid::new("factorial_metrics").striped(true).show(ui, |ui| {
                            ui.label("ARM"); ui.label("POP"); ui.label("FOOD / agent"); ui.end_row();
                            for (i, arm) in rep.arms.iter().enumerate() {
                                ui.colored_label(Color32::from_rgb(184, 158, 255), &arm.code);
                                ui.label(arm.outcome.population_final.to_string());
                                ui.label(format!("{:.1}", arm.outcome.food_per_initial_agent));
                                ui.end_row(); let _ = i;
                            }
                        });
                    });
            }
            ui.add_space(7.0);
            ui.separator();
            });
            });
            ui.label(egui::RichText::new("PERSISTENCE · GPU BUDGET").size(11.0).strong().color(Color32::from_rgb(162, 137, 255)));
            ui.horizontal(|ui| { ui.add(egui::TextEdit::singleline(&mut self.path).desired_width(195.0));
                let ready = self.worker_available && !self.worker.busy();
                if ui.add_enabled(ready, egui::Button::new("SAVE")).clicked() {
                    self.submit(WorldCommand::Save(self.path.clone().into()));
                }
                if ui.add_enabled(ready, egui::Button::new("LOAD")).clicked()
                    && self.submit(WorldCommand::Load(self.path.clone().into())) {
                    self.running = false;
                    self.accumulator = 0.0;
                }
            });
            if self.dimension == Dimension::Aetherium {
                let mut quality = self.aetherium_quality;
                ui.horizontal(|ui| {
                    ui.label("Body / field detail");
                    egui::ComboBox::from_id_salt("aetherium_quality").selected_text(format!("{quality:?}"))
                        .show_ui(ui, |ui| {
                            for q in [Quality::Low, Quality::Balanced, Quality::High] {
                                ui.selectable_value(&mut quality, q, format!("{q:?}"));
                            }
                        });
                    if ui.button("Recenter").clicked() { self.aetherium_camera = Camera::default(); }
                });
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.habitat_layer, 0, "Habitat");
                    ui.selectable_value(&mut self.habitat_layer, 1, "Food");
                    ui.selectable_value(&mut self.habitat_layer, 2, "Hazard");
                });
                ui.small(match self.habitat_layer { 1 => "Teal: measured food 0–1 per cell",
                    2 => "Magenta: measured hazard 0–0.2 per cell", _ => "Contours: food · magenta: hazard · shimmer: effect" });
                if quality != self.aetherium_quality {
                    self.aetherium_quality = quality;
                    self.field = None;
                }
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.motion, "Ambient motion");
                    if ui.button("Observe · F9").clicked() { self.cinema = !self.cinema; }
                });
                // A tick invalidates the upload cache before this rail is painted. Keep this row
                // present while draw_aetherium rebuilds it later in the same update.
                instrument_row(ui, "Field packet", &format!("{:.1} KiB",self.field_packet_bytes as f32 / 1024.0));
            }
            if let Some(id) = self.selected_id {
                ui.add_space(4.0);
                ui.label(format!("SPECIMEN {id}"));
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(), 320.0),
                    egui::Layout::top_down(egui::Align::LEFT), |ui| {
                if let Some(org) = self.selected() {
                    instrument_row(ui, "Energy", &format!("{:.3}",org.energy));
                    instrument_row(ui, "Age / ticks", &org.age.to_string());
                    instrument_row(ui, "Memory traces", &org.memories.len().to_string());
                    instrument_row(ui, "Position", &format!("({}, {})",org.x,org.y));
                    instrument_row(ui, "Parent", &org.parent_id.map_or_else(|| "founder".into(), |id| id.to_string()));
                    instrument_row(ui, "Food collected", &org.food_collected.to_string());
                    instrument_row(ui, "Threat encounters", &org.threats_encountered.to_string());
                    instrument_row(ui,"Last action",["stay", "north", "east", "south", "west"][usize::from(org.last_action.min(4))]);
                    for (label, value) in [("Exploration / sensors", org.genome.exploration),
                        ("Risk sensitivity / armor", org.genome.risk_sensitivity),
                        ("Sociality / signaling", org.genome.sociality),
                        ("Learning rate / core", org.genome.learning_rate)] {
                        ui.add(egui::ProgressBar::new(value).text(format!("{label}  {value:.3}")));
                    }
                    ui.small("Morphology is an artistic encoding of these traits.");
                } else {
                    ui.label("This specimen is no longer living.");
                    ui.small("Its recorded parentage remains available in Lineage.");
                }
                });
                if let Some(record) = self.sim.genealogy.iter().find(|r| r.id == id) {
                    instrument_row(ui,"Birth tick",&record.birth_tick.to_string());
                    instrument_row(ui,"Death tick",&record.death_tick.map_or_else(|| "not recorded".into(),|t|t.to_string()));
                    let parent = record.parent_id;
                    if let Some(parent) = parent && ui.button(format!("Follow parent {parent}")).clicked() {
                        self.selected_id = Some(parent);
                        self.view = View::Genealogy;
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    for (view, label) in [(View::Dreams, "Enter dream"), (View::SharedDreams, "Group"),
                        (View::Memory, "Memories"), (View::Genealogy, "Lineage"), (View::Cognition,"Cognition")]
                    {
                        if ui.button(label).clicked() { self.view = view; }
                    }
                });
            }
            ui.add(egui::Slider::new(&mut self.instance_budget, 256..=32_768).logarithmic(true).text("draw-instance budget"));
            ui.add(egui::DragValue::new(&mut self.next_seed).prefix("next reset seed "));
            ui.add_space(8.0);
            ui.separator();
            ui.label(egui::RichText::new("LIVE INSTRUMENTATION").size(11.0).strong().color(Color32::from_rgb(162, 137, 255)));
            for (name, value) in [
                ("Organisms", self.sim.population.len() as u64),
                ("Memory traces", self.sim.memory_count as u64),
                ("Replay nodes", self.sim.stats.dream_nodes),
                ("Recursive nodes", self.sim.stats.recursive_nodes),
                ("Dream scenes", self.sim.stats.executable_scenes),
                ("Memory exchanges", self.sim.stats.exchange_copies),
                ("Shared scenes", self.sim.stats.shared_dream_sessions),
                ("Participant appearances", self.sim.stats.shared_dream_participants),
                ("Group habitats", self.sim.stats.collective_scenes),
                ("Nested trials", self.sim.stats.nested_trials),
            ] { instrument_row(ui, name, &value.to_string()); }
            instrument_row(ui, "UI preparation", &format!("{:7.2} ms", self.render_ms));
            instrument_row(ui, "UI p95 / 120 updates", &format!("{:7.2} ms", self.update_p95_ms));
            instrument_row(ui, "UI update frequency", &format!("{:6.1} /s", self.fps));
            ui.small("UI timing excludes GPU and presentation.");
            instrument_row(ui, "WGPU renderer", if self.wgpu_active { "active" } else { "unavailable" });
            ui.collapsing("Current genome distributions", |ui| {
                for (name, index) in [("Exploration",0),("Risk sensitivity",1),("Sociality",2),("Learning rate",3)] {
                    let mut bins = [0_usize;10];
                    for o in &self.sim.population {
                        let value = [o.genome.exploration,o.genome.risk_sensitivity,o.genome.sociality,o.genome.learning_rate][index];
                        bins[((value.clamp(0.0,1.0)*10.0) as usize).min(9)] += 1;
                    }
                    ui.small(name);
                    let (rect, response) = ui.allocate_exact_size(Vec2::new(270.0,40.0),Sense::hover());
                    let max = *bins.iter().max().unwrap_or(&1).max(&1) as f32;
                    for (i, count) in bins.iter().enumerate() {
                        let w = rect.width()/10.0;
                        let r = Rect::from_min_max(Pos2::new(rect.left()+i as f32*w,rect.bottom()-rect.height()* *count as f32/max),
                            Pos2::new(rect.left()+(i+1) as f32*w-2.0,rect.bottom()));
                        ui.painter().rect_filled(r,2.0,Color32::from_rgb(122,83,192));
                    }
                    response.on_hover_text(format!("10 equal bins across 0–1; current living organisms only. Counts: {bins:?}"));
                }
            });
            ui.add_space(8.0);
            ui.separator();
            ui.label(egui::RichText::new(&self.notice).size(10.5).color(Color32::from_rgb(145, 143, 166)));
            ui.add_space(4.0);
            ui.label(egui::RichText::new("MODEL NOTE").size(10.0).strong().color(Color32::from_rgb(255, 184, 92)));
            ui.label(egui::RichText::new("“Dream” denotes programmed offline replay or synthetic simulation. Emotional values are numeric proxies; no subjective experience is measured or claimed.").size(10.5).color(Color32::from_rgb(173, 166, 182)));
            });
        });
    }

    fn start_ridge_replay(&mut self, path: std::path::PathBuf) {
        self.ridge_result = None;
        match crate::ridge_desk::start(path) {
            Ok(job) => {
                self.ridge_job = Some(job);
                self.ridge_status = "Replaying 16 fixed seed blocks…".into();
            }
            Err(e) => self.ridge_status = format!("Not verified: {e:#}"),
        }
    }

    fn ridge_evidence(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.ridge_job {
            match job.try_recv() {
                Ok(result) => {
                    self.ridge_job = None;
                    if self.ridge_startup {
                        let title = if result.is_ok() {
                            "ONEIRIC | Ridge Evidence verified"
                        } else {
                            "ONEIRIC | Ridge Evidence not verified"
                        };
                        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.into()));
                    }
                    match result {
                        Ok(report) => {
                            self.ridge_result = Some(report);
                            self.ridge_status =
                                "Verified · independent replay matched the archive byte-for-byte."
                                    .into();
                        }
                        Err(error) => self.ridge_status = format!("Not verified: {error}"),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.ridge_job = None;
                    self.ridge_status = "Not verified: the replay worker disconnected.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(60))
                }
            }
        }
        if !self.ridge_open {
            return;
        }
        let mut open = self.ridge_open;
        egui::Window::new("Ridge Evidence").open(&mut open).default_width(660.0)
            .default_height(475.0).resizable(true).show(ctx, |ui| {
                ui.label("Open a local ridge-confirmation.json archive. Replay is read-only and runs outside the live observatory.");
                let ready = self.ridge_job.is_none();
                ui.horizontal(|ui| {
                    if ui.add_enabled(ready, egui::TextEdit::singleline(&mut self.ridge_path).desired_width(335.0)).changed() {
                        self.ridge_result = None;
                        self.ridge_status = "Choose Replay and verify.".into();
                        if self.ridge_startup {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Title("ONEIRIC | Ridge Evidence awaiting replay".into()));
                        }
                    }
                    if ui.add_enabled(ready && !self.ridge_path.trim().is_empty(), egui::Button::new("Replay and verify")).clicked() {
                        self.start_ridge_replay(self.ridge_path.trim().into());
                        ctx.request_repaint_after(Duration::from_millis(60));
                    }
                    if !ready { ui.spinner(); }
                });
                ui.label(&self.ridge_status);
                if let Some(report) = &self.ridge_result {
                    ui.separator();
                    ui.label(egui::RichText::new(format!("{} seed blocks · {} paired rosters",report.blocks.len(),report.paired_rosters)).strong());
                    ui.label(format!("{} positive / {} negative / {} ties · mean {:+.6} · one-sided sign p {:.6}",
                        report.positive,report.negative,report.ties,report.mean,report.one_sided_exact_sign_p));
                    ui.small("Each seed is one independent row. No directional support does not prove the layouts equivalent.");
                    egui::ScrollArea::vertical().max_height(315.0).show(ui, |ui| {
                        egui::Grid::new("ridge-evidence-paired-grid").striped(true).spacing([16.0,5.0]).show(ui, |ui| {
                            for label in ["Seed (hex)", "Rosters", "Bank: shared − rooms", "Ridge: shared − rooms", "Bank − ridge"] {
                                ui.strong(label);
                            }
                            ui.end_row();
                            for row in &report.blocks {
                                ui.monospace(format!("{:016x}",row.seed));
                                ui.monospace(row.paired_rosters.to_string());
                                ui.monospace(format!("{:+.6}",row.bank_shared_minus_partitioned));
                                ui.monospace(format!("{:+.6}",row.ridge_shared_minus_partitioned));
                                ui.monospace(format!("{:+.6}",row.bank_minus_ridge));
                                ui.end_row();
                            }
                        });
                    });
                }
            });
        self.ridge_open = open;
    }

    fn topbar(&mut self, ctx: &egui::Context) {
        let compact = ctx.screen_rect().width() < 1_320.0;
        egui::TopBottomPanel::top("brand_bar")
            .exact_height(62.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(5.0);
                    ui.label(
                        egui::RichText::new("◉")
                            .size(30.0)
                            .color(Color32::from_rgb(191, 116, 255)),
                    );
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("ONEIRIC")
                                .size(20.0)
                                .strong()
                                .color(Color32::from_rgb(237, 232, 255)),
                        );
                        ui.label(
                            egui::RichText::new("EXPERIMENTAL ARTIFICIAL DREAM ARCHITECTURE")
                                .size(9.5)
                                .color(Color32::from_rgb(141, 132, 177)),
                        );
                    });
                    ui.add_space(24.0);
                    ui.separator();
                    ui.selectable_value(
                        &mut self.view,
                        View::Waking,
                        if compact { "World" } else { "01  WAKING WORLD" },
                    );
                    ui.selectable_value(
                        &mut self.view,
                        View::Dreams,
                        if compact {
                            "Dream"
                        } else {
                            "02  DREAM STRUCTURE"
                        },
                    );
                    ui.selectable_value(
                        &mut self.view,
                        View::SharedDreams,
                        if compact {
                            "Group"
                        } else {
                            "03  SHARED DREAMS"
                        },
                    );
                    ui.selectable_value(
                        &mut self.view,
                        View::Memory,
                        if compact {
                            "Memory"
                        } else {
                            "04  MEMORY NETWORK"
                        },
                    );
                    ui.selectable_value(
                        &mut self.view,
                        View::Genealogy,
                        if compact { "Lineage" } else { "05  LINEAGE" },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.selectable_value(&mut self.dimension, Dimension::ThreeD, "3D ORBIT");
                        ui.selectable_value(&mut self.dimension, Dimension::TwoD, "2D FIELD");
                        if self.wgpu_active {
                            ui.selectable_value(
                                &mut self.dimension,
                                Dimension::Aetherium,
                                "AETHERIUM",
                            );
                        }
                        ui.add_space(14.0);
                        ui.label(egui::RichText::new("● LIVE STATE").size(10.0).color(
                            if self.running {
                                Color32::from_rgb(73, 228, 183)
                            } else {
                                Color32::from_rgb(157, 151, 173)
                            },
                        ));
                    });
                });
            });
    }

    fn draw_main(&mut self, ctx: &egui::Context, dt: f32) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(6, 7, 12))
                    .inner_margin(12.0),
            )
            .show(ctx, |ui| {
                let available_h = ui.available_height();
                let view_h = if self.cinema {
                    available_h
                } else {
                    (available_h - 218.0).max(260.0)
                };
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), view_h),
                    Sense::click_and_drag(),
                );
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 7.0, Color32::from_rgb(8, 9, 15));
                painter.rect_stroke(
                    rect,
                    7.0,
                    Stroke::new(1.0_f32, Color32::from_rgb(35, 32, 55)),
                    egui::StrokeKind::Inside,
                );
                let immersive = self.view == View::Waking && self.dimension == Dimension::Aetherium;
                if immersive {
                    if response.dragged() {
                        let delta = ctx.input(|i| i.pointer.delta());
                        self.aetherium_camera.pan(rect, &self.sim.world, delta);
                    }
                    if response.hovered() {
                        let (scroll, pointer) =
                            ctx.input(|i| (i.raw_scroll_delta.y, i.pointer.hover_pos()));
                        if let Some(pointer) = pointer
                            && scroll != 0.0
                        {
                            self.aetherium_camera
                                .zoom_at(rect, &self.sim.world, pointer, scroll);
                        }
                    }
                    if response.double_clicked() {
                        self.aetherium_camera = Camera::default();
                    }
                    self.aetherium_camera.advance(dt, self.motion);
                    let point = if response.clicked() && !response.double_clicked() {
                        response.interact_pointer_pos()
                    } else {
                        None
                    };
                    self.draw_aetherium(&painter, rect, point);
                } else {
                    if response.dragged() && self.dimension == Dimension::ThreeD {
                        let d = ctx.input(|i| i.pointer.delta());
                        self.target_yaw += d.x * 0.006;
                        self.pitch = (self.pitch - d.y * 0.004).clamp(0.12, 1.35);
                    }
                    if response.hovered() {
                        let scroll = ui.input(|i| i.raw_scroll_delta.y);
                        if scroll != 0.0 {
                            self.zoom = (self.zoom * (1.0 + scroll * 0.001)).clamp(0.45, 2.5);
                        }
                    }
                    self.yaw += (self.target_yaw - self.yaw) * 0.15;
                    match self.view {
                        View::Waking => self.draw_world(&painter, rect),
                        View::Dreams => self.draw_dreams(&painter, rect),
                        View::SharedDreams => self.draw_shared_dreams(&painter, rect),
                        View::Memory => self.draw_memory(&painter, rect),
                        View::Genealogy => self.draw_genealogy(&painter, rect),
                        View::Cognition => self.draw_cognition(&painter, rect),
                    }
                    if response.clicked()
                        && self.view == View::Waking
                        && let Some(pointer) = response.interact_pointer_pos()
                    {
                        self.select_nearest(rect, pointer);
                    }
                }
                if !self.cinema {
                    self.draw_chart(ui);
                }
            });
    }

    fn draw_aetherium(&mut self, painter: &egui::Painter, rect: Rect, click: Option<Pos2>) {
        let field = self.field.get_or_insert_with(|| {
            self.field_revision = self.field_revision.wrapping_add(1);
            Arc::new(Field::new(
                &self.sim.world,
                self.field_revision,
                self.aetherium_quality,
            ))
        });
        self.field_packet_bytes = field.upload_bytes();
        let time = if self.motion {
            self.clock.elapsed().as_secs_f32() % 3_600.0
        } else {
            0.0
        };
        let frame = aetherium::Pass {
            field: Arc::clone(field),
            mapping: self.aetherium_camera.mapping(rect, &self.sim.world),
            time,
            quality: self.aetherium_quality,
            aspect: rect.width() / rect.height().max(1.0),
            layer: self.habitat_layer,
        };
        let mapping = frame.mapping;
        let quality = frame.quality;
        painter.add(eframe::egui_wgpu::Callback::new_paint_callback(rect, frame));
        let marks = aetherium::Marks {
            motion: &self.organism_motion,
            mapping,
            time,
            quality,
        };
        let (nearest, visible) =
            aetherium::markers(&self.sim, painter, rect, &marks, self.selected_id, click);
        if click.is_some() {
            self.selected_id = nearest;
        }
        let text = Color32::from_rgb(213, 205, 235);
        painter.text(
            rect.left_top() + Vec2::new(16., 14.),
            egui::Align2::LEFT_TOP,
            "A E T H E R I U M   /   L I V E   H A B I T A T",
            FontId::monospace(13.0),
            text,
        );
        painter.text(
            rect.left_top() + Vec2::new(16., 35.),
            egui::Align2::LEFT_TOP,
            format!(
                "SEED {}    TICK {:05}    SPECIMENS {visible}/{}",
                self.sim.config.seed,
                self.sim.tick,
                self.sim.population.len()
            ),
            FontId::monospace(10.0),
            text,
        );
        painter.text(
            rect.left_bottom() + Vec2::new(16., -14.),
            egui::Align2::LEFT_BOTTOM,
            "DRAG to drift   /   WHEEL to zoom   /   CLICK to inspect   /   F9 instruments",
            FontId::monospace(10.0),
            text,
        );
        painter.text(
            rect.right_bottom() + Vec2::new(-16., -14.),
            egui::Align2::RIGHT_BOTTOM,
            "MINT waking   ·   VIOLET recent dream",
            FontId::monospace(10.0),
            text,
        );
    }

    fn draw_world(&self, painter: &egui::Painter, rect: Rect) {
        let world = &self.sim.world;
        let cell_w = rect.width() / world.width as f32;
        let cell_h = rect.height() / world.height as f32;
        let max = self.instance_budget.max(1);
        let particle_budget = (max / 8).max(1);
        let organism_reserve = (max / 4).max(1);
        let tile_budget = max
            .saturating_sub(particle_budget + organism_reserve)
            .max(1);
        let stride = ((world.food.len() as f32 / tile_budget as f32).sqrt().ceil() as usize).max(1);
        let mut tile_count = 0usize;
        let mut particle_count = 0usize;
        for y in (0..world.height).step_by(stride) {
            for x in (0..world.width).step_by(stride) {
                if tile_count >= tile_budget {
                    break;
                }
                let i = world.index(x, y);
                let food = world.food[i].clamp(0.0, 1.0);
                let hazard = world.hazard[i].clamp(0.0, 0.2) / 0.2;
                let c = Color32::from_rgb(
                    (14.0 + 35.0 * food + 16.0 * hazard) as u8,
                    (14.0 + 17.0 * food) as u8,
                    (23.0 + 42.0 * food + 35.0 * hazard) as u8,
                );
                let r = Rect::from_min_size(
                    Pos2::new(
                        rect.left() + x as f32 * cell_w,
                        rect.top() + y as f32 * cell_h,
                    ),
                    Vec2::new(cell_w * stride as f32 + 0.5, cell_h * stride as f32 + 0.5),
                );
                painter.rect_filled(r, 0.0, c);
                if hazard > 0.68 {
                    painter.circle_filled(r.center(), 1.3, Color32::from_rgb(192, 63, 107));
                }
                let available_particles = particle_budget.saturating_sub(particle_count);
                let flecks = observatory::food_particle_count(food).min(available_particles);
                if flecks > 0 {
                    let mut rng = DetRng::new(keyed_seed(
                        self.sim.config.seed,
                        0,
                        i as u64,
                        0x5041_5254_4943_4C45,
                    ));
                    for _ in 0..flecks {
                        let point = Pos2::new(
                            r.left() + 0.12 * r.width() + rng.unit_f32() * 0.76 * r.width(),
                            r.top() + 0.12 * r.height() + rng.unit_f32() * 0.76 * r.height(),
                        );
                        let alpha = (72.0 + food * 150.0) as u8;
                        painter.circle_filled(
                            point,
                            0.8 + food * 1.1,
                            Color32::from_rgba_unmultiplied(104, 240, 196, alpha),
                        );
                        particle_count += 1;
                    }
                }
                tile_count += 1;
            }
        }
        let organism_budget = max.saturating_sub(tile_count + particle_count);
        let points = projected_positions(
            &self.sim,
            &self.organism_motion,
            rect,
            self.dimension,
            self.yaw,
            self.pitch,
            self.zoom,
        );
        let mut organism_count = 0usize;
        let mut bodies = egui::epaint::Mesh::default();
        for &(idx, pos, depth) in points.iter().take(organism_budget) {
            if organism_count >= organism_budget {
                break;
            }
            let org = &self.sim.population[idx];
            let hue = (org.energy / 9.0).clamp(0.0, 1.0);
            let color =
                Color32::from_rgb((118.0 + 103.0 * hue) as u8, (80.0 + 116.0 * hue) as u8, 255);
            let size = (2.3 + org.energy.clamp(0.0, 9.0) * 0.32) * self.zoom;
            let mut pose = self.organism_motion.pose(
                org,
                Vec2::new(f32::from(world.width), f32::from(world.height)),
            );
            if self.dimension == Dimension::ThreeD {
                pose.heading += self.yaw;
            }
            crate::creature::append(
                &mut bodies,
                org,
                pos,
                pose,
                crate::creature::Style {
                    size,
                    detail: if self.selected_id == Some(org.id) {
                        9
                    } else {
                        5
                    },
                    color,
                    ambient: if self.motion {
                        self.clock.elapsed().as_secs_f32()
                    } else {
                        0.0
                    },
                },
            );
            if self.selected_id == Some(org.id) {
                painter.circle_stroke(pos, size + 4.0, Stroke::new(1.5_f32, Color32::WHITE));
            }
            let _ = depth;
            organism_count += 1;
        }
        painter.add(egui::Shape::mesh(bodies));
        let (_, total) = observatory::render_counts(
            &self.sim.world,
            self.sim.population.len(),
            self.instance_budget,
        );
        let drawn = tile_count + particle_count + organism_count;
        painter.text(
            rect.left_top() + Vec2::new(14.0, 12.0),
            egui::Align2::LEFT_TOP,
            format!(
                "HYPNOS · {}  ×  {}    ·    {} agents · {} / {} draw instances",
                world.width,
                world.height,
                self.sim.population.len(),
                drawn,
                total
            ),
            FontId::monospace(12.0),
            Color32::from_rgb(199, 188, 227),
        );
        if self.dimension == Dimension::ThreeD {
            painter.text(
                rect.right_top() + Vec2::new(-14.0, 12.0),
                egui::Align2::RIGHT_TOP,
                "DRAG · ORBIT     SCROLL · ZOOM",
                FontId::monospace(10.0),
                Color32::from_rgb(135, 128, 158),
            );
        }
        if let Some(org) = self.selected() {
            painter.text(
                rect.left_bottom() + Vec2::new(13.0, -12.0),
                egui::Align2::LEFT_BOTTOM,
                format!(
                    "ID {:04}  ·  energy {:.2}  ·  age {}  ·  {} traces",
                    org.id,
                    org.energy,
                    org.age,
                    org.memories.len()
                ),
                FontId::monospace(11.0),
                Color32::from_rgb(227, 222, 246),
            );
        }
    }

    fn draw_dreams(&self, painter: &egui::Painter, rect: Rect) {
        if self.sim.config.dream_mode != DreamMode::Replay {
            if let Some(trial) = &self.sim.nested_trial
                && Some(trial.organism_id) == self.selected_id
                && let Some(layer) = self
                    .layer_cursor
                    .checked_sub(1)
                    .and_then(|i| trial.layers.get(i))
            {
                self.draw_nested_layer(painter, rect, trial, layer);
                return;
            }
            if let Some(scene) = self.sim.executable_scene.as_ref()
                && Some(scene.organism_id) == self.selected_id
            {
                self.draw_dream_scene(painter, rect, scene);
            } else {
                painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                    "Select an organism in WAKING WORLD. Run an eligible dream arm until it records a scene.",
                    FontId::proportional(15.0), Color32::from_rgb(154, 149, 174));
            }
            return;
        }
        let Some(org) = self.selected() else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Select an organism in WAKING WORLD to inspect its actual stored memory fragments.",
                FontId::proportional(16.0),
                Color32::from_rgb(154, 149, 174),
            );
            return;
        };
        painter.text(
            rect.left_top() + Vec2::new(18.0, 18.0),
            egui::Align2::LEFT_TOP,
            format!(
                "MORPHEUS · organism {} · {} recorded traces · {} dream nodes in cohort",
                org.id,
                org.memories.len(),
                self.sim.stats.dream_nodes
            ),
            FontId::monospace(12.0),
            Color32::from_rgb(210, 196, 255),
        );
        if self.sim.dream_history.is_empty() {
            painter.text(rect.center(),egui::Align2::CENTER_CENTER,"No dream replay nodes have been recorded yet. Enable RUN and wait for a sleep interval; traces appear only when replay executes.",FontId::proportional(15.0),Color32::from_rgb(152,144,170));
            return;
        }
        let nodes: Vec<_> = self
            .sim
            .dream_history
            .iter()
            .filter(|n| n.organism_id == org.id)
            .rev()
            .take(500)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        if nodes.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "This organism has not yet entered a recorded replay cycle.",
                FontId::proportional(15.0),
                Color32::from_rgb(152, 144, 170),
            );
            return;
        }
        let inset = 50.0;
        let xspan = (rect.width() - 2.0 * inset).max(1.0);
        let yspan = (rect.height() - 2.0 * inset).max(1.0);
        let max_tick = nodes.iter().map(|n| n.tick).max().unwrap_or(1).max(1) as f32;
        let max_depth = self.sim.config.recursion_depth.max(1) as f32;
        let by_id: std::collections::BTreeMap<u64, Pos2> = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let x = rect.left()
                    + inset
                    + xspan
                        * ((n.tick as f32 / max_tick * 0.75)
                            + (i as f32 / nodes.len().max(1) as f32 * 0.25));
                let y = rect.top() + inset + yspan * (n.depth as f32 / max_depth);
                (n.id, Pos2::new(x, y))
            })
            .collect();
        for n in &nodes {
            if let (Some(parent), Some(&a), Some(&b)) = (
                n.parent_id,
                by_id.get(&n.id),
                n.parent_id.and_then(|p| by_id.get(&p)),
            ) {
                let _ = parent;
                painter.line_segment(
                    [a, b],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(160, 100, 255, 85)),
                );
            }
        }
        for (i, n) in nodes.iter().enumerate() {
            let p = by_id[&n.id];
            let color = cue_color(n.cue);
            let r = 3.0 + (n.valence.abs() * 1.8);
            painter.circle_filled(
                p,
                r * 2.8,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 23),
            );
            painter.circle_filled(p, r, color);
            if i % 12 == 0 {
                painter.text(
                    p + Vec2::new(0.0, 11.0),
                    egui::Align2::CENTER_TOP,
                    format!("{} · d{}", cue_name(n.cue), n.depth),
                    FontId::monospace(9.0),
                    Color32::from_rgb(176, 168, 193),
                );
            }
        }
        painter.text(
            rect.left_bottom() + Vec2::new(15.0, -12.0),
            egui::Align2::LEFT_BOTTOM,
            format!(
                "{} visible nodes · depth cap {} · per-cycle budget {} · threat fragments {}",
                nodes.len(),
                self.sim.config.recursion_depth,
                self.sim.config.dream_node_budget,
                nodes
                    .iter()
                    .filter(|n| n.cue == crate::model::Cue::Threat)
                    .count()
            ),
            FontId::monospace(10.5),
            Color32::from_rgb(192, 181, 216),
        );
    }

    fn draw_dream_scene(&self, painter: &egui::Painter, rect: Rect, scene: &Scene) {
        let name = match scene.distortion {
            Distortion::None => "Neutral reconstruction",
            Distortion::ResourceDrift => "Resource drift",
            Distortion::HazardFront => "Hazard front",
            Distortion::Mosaic => "Memory mosaic",
        };
        let obs = scene.anchor.observation;
        self.draw_solo_paths(
            painter,
            rect,
            SoloView {
                title: format!(
                    "MORPHEUS · {name} · organism {} · tick {}",
                    scene.organism_id, scene.tick
                ),
                subtitle: format!(
                    "Observed anchor: ({}, {}) at tick {} · ◇ sourced tile",
                    obs.x, obs.y, scene.anchor.original_tick
                ),
                tiles: &scene.initial_tiles,
                paths: [&scene.familiar, &scene.alternative],
                footer: format!(
                    "Violet familiar {:+.2} · Mint alternative {:+.2} · Waking update {:+.3}",
                    scene.familiar.utility, scene.alternative.utility, scene.applied_delta
                ),
            },
        );
    }

    fn draw_nested_layer(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        trial: &nested::Trial,
        layer: &nested::Layer,
    ) {
        let parent = layer
            .parent
            .map_or_else(|| "root".to_owned(), |i| (i + 1).to_string());
        self.draw_solo_paths(
            painter,
            rect,
            SoloView {
                title: format!(
                    "OUROBOROS · layer {} of {} · depth {} · parent {parent}",
                    layer.index + 1,
                    trial.layers.len(),
                    layer.depth
                ),
                subtitle: format!(
                    "From parent position ({}, {}) · {} / {} added decisions · ◇ sourced tile",
                    layer.source_x, layer.source_y, trial.decisions, trial.budget
                ),
                tiles: &layer.initial_tiles,
                paths: [&layer.reference, &layer.alternate],
                footer: format!(
                    "Violet reference {:+.2} · Mint alternative {:+.2} · Whole-trial update {:+.3}",
                    layer.reference.utility, layer.alternate.utility, trial.applied_delta
                ),
            },
        );
    }

    fn draw_solo_paths(&self, painter: &egui::Painter, rect: Rect, view: SoloView<'_>) {
        let text = Color32::from_rgb(211, 196, 245);
        painter.text(
            rect.left_top() + Vec2::new(16.0, 15.0),
            egui::Align2::LEFT_TOP,
            view.title,
            FontId::monospace(14.0),
            text,
        );
        painter.text(
            rect.left_top() + Vec2::new(16.0, 38.0),
            egui::Align2::LEFT_TOP,
            view.subtitle,
            FontId::monospace(11.0),
            text,
        );
        let size = (rect.height() - 112.0).min(rect.width() - 48.0).max(50.0);
        let cells = counterfactual::SIDE;
        let step = size / cells as f32;
        let origin = Pos2::new(rect.center().x - size / 2.0, rect.top() + 64.0);
        for (index, tile) in view.tiles.iter().enumerate() {
            let pos =
                origin + Vec2::new((index % cells) as f32 * step, (index / cells) as f32 * step);
            let area = Rect::from_min_size(pos, Vec2::splat((step - 2.0).max(1.0)));
            let food = tile.food.sqrt();
            let hazard = tile.hazard.sqrt();
            let color = Color32::from_rgb(
                (23.0 + hazard * 155.0) as u8,
                (16.0 + food * 115.0) as u8,
                (40.0 + food * 82.0 + hazard * 27.0) as u8,
            );
            painter.rect_filled(area, 4.0, color);
            if tile.food_source.is_some() || tile.hazard_source.is_some() {
                painter.text(
                    area.left_top() + Vec2::splat(4.0),
                    egui::Align2::LEFT_TOP,
                    "◇",
                    FontId::monospace(10.0),
                    text,
                );
            }
        }
        let center = |x: u8, y: u8| {
            origin + Vec2::new((f32::from(x) + 0.5) * step, (f32::from(y) + 0.5) * step)
        };
        let familiar_color = Color32::from_rgb(205, 156, 255);
        let alternative_color = Color32::from_rgb(120, 251, 218);
        for (path, color, offset) in [
            (view.paths[0], familiar_color, -step * 0.10),
            (view.paths[1], alternative_color, step * 0.10),
        ] {
            let mut from = center(3, 3) + Vec2::splat(offset);
            for (i, movement) in path.transitions.iter().enumerate() {
                let to = center(movement.x, movement.y) + Vec2::splat(offset);
                painter.line_segment([from, to], Stroke::new(2.4_f32, color));
                painter.circle_filled(
                    to,
                    if i + 1 == path.transitions.len() {
                        5.0
                    } else {
                        2.7
                    },
                    color,
                );
                from = to;
            }
        }
        painter.text(
            Pos2::new(origin.x, origin.y + size + 8.0),
            egui::Align2::LEFT_TOP,
            view.footer,
            FontId::monospace(11.0),
            text,
        );
    }

    fn draw_collective(&self, painter: &egui::Painter, rect: Rect, scene: &collective::Scene) {
        let horizon = self.collective_cursor.min(counterfactual::HORIZON);
        let title = Color32::from_rgb(221, 213, 246);
        let side = counterfactual::SIDE;
        let size = (rect.height() - 130.0).min(rect.width() - 34.0).max(50.0);
        let unit = size / side as f32;
        let origin = Pos2::new(rect.center().x - size / 2.0, rect.top() + 66.0);
        let center = |i: usize| {
            origin
                + Vec2::new(
                    ((i % side) as f32 + 0.5) * unit,
                    ((i / side) as f32 + 0.5) * unit,
                )
        };
        let mut spent = [0_u32; counterfactual::SIDE * counterfactual::SIDE];
        let mut claims = [0_u8; counterfactual::SIDE * counterfactual::SIDE];
        for participant in &scene.participants {
            for movement in participant.moves.iter().take(horizon) {
                spent[usize::from(movement.destination)] += u32::from(movement.harvest);
            }
            if horizon > 0 {
                claims[usize::from(participant.moves[horizon - 1].destination)] += 1;
            }
        }
        let total_spent: u32 = spent.iter().sum();
        painter.text(
            rect.left_top() + Vec2::new(16.0, 16.0),
            egui::Align2::LEFT_TOP,
            format!(
                "PHANTASOS · {} · tick {} · step {horizon}/{}",
                shared_mode_name(scene.mode),
                scene.tick,
                counterfactual::HORIZON
            ),
            FontId::monospace(14.0),
            title,
        );
        painter.text(
            rect.left_top() + Vec2::new(16.0, 39.0),
            egui::Align2::LEFT_TOP,
            format!(
                "{} participants · {} food quanta remain · ◇ observation source",
                scene.participants.len(),
                scene.starting_food - total_spent
            ),
            FontId::monospace(11.5),
            title,
        );
        for (i, tile) in scene.tiles.iter().enumerate() {
            let scale = if scene.mode == SharedMode::IsolatedRooms {
                scene.participants.len() as f32
            } else {
                1.0
            };
            let available = ((tile.food * 10_000.0).round() * scale - spent[i] as f32).max(0.0)
                / (10_000.0 * scale);
            let food = available.sqrt();
            let hazard = tile.hazard.sqrt();
            let r = Rect::from_center_size(center(i), Vec2::splat((unit - 2.0).max(1.0)));
            painter.rect_filled(
                r,
                5.0,
                Color32::from_rgb(
                    (19.0 + 127.0 * hazard) as u8,
                    (19.0 + 132.0 * food) as u8,
                    (42.0 + food * 94.0 + hazard * 24.0) as u8,
                ),
            );
            if claims[i] > 1 && scene.mode == SharedMode::SharedHabitat {
                painter.rect_stroke(
                    r.shrink(3.0),
                    4.0,
                    Stroke::new(1.5_f32, Color32::from_rgb(237, 201, 120)),
                    egui::StrokeKind::Inside,
                );
            }
            if tile.food_source.is_some() || tile.hazard_source.is_some() {
                painter.text(
                    r.left_top() + Vec2::splat(4.0),
                    egui::Align2::LEFT_TOP,
                    "◇",
                    FontId::monospace(10.0),
                    title,
                );
            }
        }
        let colors = [
            Color32::from_rgb(213, 162, 255),
            Color32::from_rgb(110, 243, 212),
            Color32::from_rgb(246, 194, 114),
            Color32::from_rgb(122, 185, 255),
        ];
        for (index, participant) in scene.participants.iter().enumerate() {
            let color = colors[index];
            let offset = Vec2::splat((index as f32 - 1.5) * unit * 0.11);
            let mut from = center(usize::from(participant.start)) + offset;
            for movement in participant.moves.iter().take(horizon) {
                let to = center(usize::from(movement.destination)) + offset;
                painter.line_segment([from, to], Stroke::new(2.1_f32, color));
                from = to;
            }
            painter.circle_filled(from, 5.0, color);
            painter.text(
                from + Vec2::new(7.0, -7.0),
                egui::Align2::LEFT_BOTTOM,
                participant.id.to_string(),
                FontId::monospace(10.0),
                color,
            );
        }
        let label = if scene.mode == SharedMode::SharedHabitat {
            "Golden outline: concurrent harvesters".to_owned()
        } else {
            "Overlay of independent rooms; organisms don’t see one another".to_owned()
        };
        painter.text(
            Pos2::new(origin.x, origin.y + size + 8.0),
            egui::Align2::LEFT_TOP,
            label,
            FontId::monospace(10.0),
            title,
        );
        painter.text(
            Pos2::new(origin.x, origin.y + size + 25.0),
            egui::Align2::LEFT_TOP,
            format!(
                "Full scene: {} contested cells · {} direct exchanges",
                scene.contested_cells,
                scene.direct_transfers.len()
            ),
            FontId::monospace(10.0),
            title,
        );
    }

    fn draw_shared_dreams(&self, painter: &egui::Painter, rect: Rect) {
        if self.sim.config.shared_mode != SharedMode::Replay {
            if let Some(scene) = &self.sim.collective_scene
                && scene
                    .participants
                    .iter()
                    .any(|p| Some(p.id) == self.selected_id)
            {
                self.draw_collective(painter, rect, scene);
            } else {
                painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                    "Select an organism in WAKING WORLD and run a shared-dream arm until its group forms a scene.",
                    FontId::proportional(14.0), Color32::from_rgb(180, 169, 212));
            }
            return;
        }
        let Some(organism_id) = self.selected_id else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Select an organism in WAKING WORLD to inspect shared sessions it actually joined.",
                FontId::proportional(16.0),
                Color32::from_rgb(154, 149, 174),
            );
            return;
        };
        let sessions: Vec<_> = self
            .sim
            .shared_dream_history
            .iter()
            .rev()
            .filter(|session| session.participant_ids.contains(&organism_id))
            .take(16)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        painter.text(
            rect.left_top() + Vec2::new(18.0, 18.0),
            egui::Align2::LEFT_TOP,
            format!(
                "PHANTASOS · organism {organism_id} · {} recorded group scenes · {} total participants",
                self.sim.stats.shared_dream_sessions,
                self.sim.stats.shared_dream_participants
            ),
            FontId::monospace(12.0),
            Color32::from_rgb(210, 196, 255),
        );
        if sessions.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No shared scene recorded for this organism. Enable DREAMS and SHARED DREAMS, then reach a sleep interval with nearby social organisms holding memory traces.",
                FontId::proportional(15.0),
                Color32::from_rgb(152, 144, 170),
            );
            return;
        }

        let left = rect.left() + 110.0;
        let right = rect.right() - 300.0;
        let top = rect.top() + 58.0;
        let bottom = rect.bottom() - 45.0;
        let max_tick = self.sim.tick.max(1) as f32;
        let row_height = ((bottom - top) / sessions.len() as f32).max(18.0);
        painter.line_segment(
            [Pos2::new(left, top), Pos2::new(left, bottom)],
            Stroke::new(1.0_f32, Color32::from_rgb(55, 46, 78)),
        );
        for (row, session) in sessions.iter().enumerate() {
            let y = top + row_height * (row as f32 + 0.5);
            let x = left + (right - left) * (session.tick as f32 / max_tick).clamp(0.0, 1.0);
            let center = Pos2::new(x, y);
            painter.line_segment(
                [Pos2::new(left, y), Pos2::new(right, y)],
                Stroke::new(0.5_f32, Color32::from_rgb(32, 29, 44)),
            );
            painter.circle_filled(
                center,
                13.0,
                Color32::from_rgba_unmultiplied(171, 111, 255, 30),
            );
            painter.circle_filled(center, 5.0, Color32::from_rgb(188, 139, 255));
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                session.participant_ids.len().to_string(),
                FontId::monospace(8.0),
                Color32::WHITE,
            );

            let visible_fragments = session.fragments.len().min(12);
            for (index, fragment) in session.fragments.iter().take(visible_fragments).enumerate() {
                let angle = index as f32 * std::f32::consts::TAU / visible_fragments.max(1) as f32;
                let radius = 24.0 + (index % 3) as f32 * 4.0;
                let point = center + Vec2::new(angle.cos() * radius, angle.sin() * radius);
                let color = cue_color(fragment.cue);
                painter.line_segment(
                    [center, point],
                    Stroke::new(
                        0.8_f32,
                        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 82),
                    ),
                );
                painter.circle_filled(
                    point,
                    5.0,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28),
                );
                painter.circle_filled(point, 2.5 + fragment.salience.clamp(0.0, 1.0) * 1.5, color);
            }
            let summary = format!(
                "tick {} · members {} · fragments {}{}",
                session.tick,
                session.participant_ids.len(),
                session.fragments.len(),
                if session.learning_applied {
                    " · policy updates applied"
                } else {
                    " · no policy update"
                }
            );
            painter.text(
                Pos2::new(rect.right() - 14.0, y),
                egui::Align2::RIGHT_CENTER,
                summary,
                FontId::monospace(9.5),
                Color32::from_rgb(181, 172, 203),
            );
        }
        painter.text(
            Pos2::new((left + right) * 0.5, rect.bottom() - 12.0),
            egui::Align2::CENTER_BOTTOM,
            "simulation tick →   ·   core numeral = members   ·   colored fragments retain source provenance",
            FontId::monospace(9.5),
            Color32::from_rgb(158, 151, 177),
        );
    }

    fn draw_memory(&mut self, painter: &egui::Painter, rect: Rect) {
        let Some(org) = self.selected() else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Select an organism in WAKING WORLD to inspect its memory network.",
                FontId::proportional(16.0),
                Color32::from_rgb(154, 149, 174),
            );
            return;
        };
        painter.text(
            rect.left_top() + Vec2::new(18.0, 18.0),
            egui::Align2::LEFT_TOP,
            format!("MNEMOSYNE · organism {} · associative traces", org.id),
            FontId::monospace(12.0),
            Color32::from_rgb(210, 196, 255),
        );
        let memories: Vec<_> = org.memories.iter().rev().take(96).collect();
        if memories.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No memory traces exist for this organism.",
                FontId::proportional(15.0),
                Color32::from_rgb(152, 144, 170),
            );
            return;
        }
        let center = rect.center();
        let radius = rect.width().min(rect.height()) * 0.34;
        let effect_time = self.clock.elapsed().as_secs_f32();
        let positions: Vec<Pos2> = memories
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let angle = i as f32 * std::f32::consts::TAU / memories.len() as f32
                    + (m.id % 97) as f32 * 0.002;
                let ring = 0.58 + (i % 3) as f32 * 0.21;
                Pos2::new(
                    center.x + angle.cos() * radius * ring,
                    center.y + angle.sin() * radius * ring,
                )
            })
            .collect();
        let mut edge_budget = 480;
        let mut pulse_budget = 72;
        'edges: for i in 0..memories.len() {
            for j in (i + 1)..memories.len() {
                if memories[i].cue == memories[j].cue || memories[i].symbol == memories[j].symbol {
                    if edge_budget == 0 {
                        break 'edges;
                    }
                    edge_budget -= 1;
                    painter.line_segment(
                        [positions[i], positions[j]],
                        Stroke::new(
                            if memories[i].symbol == memories[j].symbol {
                                1.2_f32
                            } else {
                                0.55_f32
                            },
                            Color32::from_rgba_unmultiplied(
                                129,
                                102,
                                191,
                                if memories[i].symbol == memories[j].symbol {
                                    95
                                } else {
                                    36
                                },
                            ),
                        ),
                    );
                    if self.motion && memories[i].symbol == memories[j].symbol && pulse_budget > 0 {
                        pulse_budget -= 1;
                        let t = (effect_time * 0.31 + ((i + j * 13) % 37) as f32 / 37.0).fract();
                        let p = positions[i].lerp(positions[j], t);
                        let r = 1.0 + memories[i].salience.min(memories[j].salience) * 1.6;
                        painter.circle_filled(p, r, Color32::from_rgb(204, 177, 251));
                    }
                }
            }
        }
        let hovered = painter.ctx().pointer_hover_pos().and_then(|cursor| {
            positions
                .iter()
                .enumerate()
                .filter_map(|(i, p)| {
                    let distance = cursor.distance(*p);
                    (distance < 16.0).then_some((i, distance))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i)
        });
        let pinned = self.memory_focus.and_then(|(owner, id, source)| {
            memories
                .iter()
                .position(|m| owner == org.id && id == m.id && source == m.source_id)
        });
        let inspected = hovered.or(pinned);
        for (i, m) in memories.iter().enumerate() {
            let p = positions[i];
            let color = cue_color(m.cue);
            let r = 3.0 + m.salience * 5.0;
            painter.circle_filled(
                p,
                r * 2.4,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22),
            );
            painter.circle_filled(p, r, color);
            if m.source_id != org.id {
                painter.circle_stroke(
                    p,
                    r + 3.0,
                    Stroke::new(0.8_f32, Color32::from_rgb(194, 153, 246)),
                );
            }
            if inspected == Some(i) {
                painter.circle_stroke(p, r + 5.0, Stroke::new(1.2_f32, Color32::WHITE));
            }
            if memories.len() <= 24
                || painter
                    .ctx()
                    .pointer_hover_pos()
                    .is_some_and(|cursor| cursor.distance(p) < 12.0)
            {
                painter.text(
                    p + Vec2::new(0.0, 11.0),
                    egui::Align2::CENTER_TOP,
                    format!("{} · a{}", cue_name(m.cue), m.action),
                    FontId::monospace(9.0),
                    Color32::from_rgb(182, 175, 198),
                );
            }
        }
        painter.text(
            rect.left_bottom() + Vec2::new(15.0, -12.0),
            egui::Align2::LEFT_BOTTOM,
            format!(
                "{}/{} recent nodes · shared cue/symbol links · moving highlights visualize association, not processing",
                memories.len(), org.memories.len()
            ),
            FontId::monospace(10.5),
            Color32::from_rgb(192, 181, 216),
        );
        if let Some(i) = inspected {
            let m = memories[i];
            let panel = Rect::from_min_size(
                rect.right_bottom() - Vec2::new(310.0, 194.0),
                Vec2::new(294.0, 150.0),
            );
            painter.rect_filled(panel, 6.0, Color32::from_rgb(18, 16, 31));
            painter.text(panel.left_top()+Vec2::splat(12.0), egui::Align2::LEFT_TOP,
                format!("MEMORY READOUT · {}\n\nID {:016x}\nSource {} · {}\nCreated {} · age {} ticks\nSalience {:.4} · reward proxy {:.3}\nAction {} · symbol {}\nHover to inspect · click to pin",
                    cue_name(m.cue),m.id,m.source_id,if m.source_id == org.id {"own observation"} else {"transferred trace"},
                    m.created_tick,self.sim.tick.saturating_sub(m.created_tick),m.salience,m.valence,m.action,m.symbol),
                FontId::monospace(10.5),Color32::from_rgb(218,206,243));
        }
        let chosen = hovered
            .filter(|_| painter.ctx().input(|i| i.pointer.primary_clicked()))
            .map(|i| (org.id, memories[i].id, memories[i].source_id));
        if let Some(chosen) = chosen {
            self.memory_focus = Some(chosen);
        }
    }

    fn draw_genealogy(&mut self, painter: &egui::Painter, rect: Rect) {
        painter.text(
            rect.left_top() + Vec2::new(18.0, 18.0),
            egui::Align2::LEFT_TOP,
            format!(
                "AWAKENING · {} retained · {} omitted · {} living · edges = retained parents",
                self.sim.genealogy.len(),
                self.sim.omitted_lineage_records(),
                self.sim.population.len()
            ),
            FontId::monospace(12.0),
            Color32::from_rgb(210, 196, 255),
        );
        if self.sim.genealogy.is_empty() {
            return;
        }
        let mut ancestry = std::collections::BTreeSet::new();
        let mut ancestor = self.selected_id;
        while let Some(id) = ancestor {
            if !ancestry.insert(id) {
                break;
            }
            ancestor = self
                .sim
                .genealogy
                .iter()
                .find(|r| r.id == id)
                .and_then(|r| r.parent_id);
        }
        let budget = self.instance_budget.clamp(32, 4_000);
        let stride = self.sim.genealogy.len().div_ceil(budget);
        let records: Vec<_> = self
            .sim
            .genealogy
            .iter()
            .enumerate()
            .filter(|(i, r)| i % stride.max(1) == 0 || ancestry.contains(&r.id))
            .map(|(_, r)| r)
            .collect();
        let max_tick = self.sim.tick.max(1) as f32;
        let left = rect.left() + 55.0;
        let right = rect.right() - 28.0;
        let top = rect.top() + 55.0;
        let bottom = rect.bottom() - 44.0;
        let row_h = (bottom - top) / records.len().max(1) as f32;
        let pos: std::collections::BTreeMap<u64, Pos2> = records
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let x = left + (right - left) * (r.birth_tick as f32 / max_tick).clamp(0.0, 1.0);
                let y = top + row_h * (i as f32 + 0.5);
                (r.id, Pos2::new(x, y))
            })
            .collect();
        for r in &records {
            if let (Some(&child_pos), Some(&parent_pos)) =
                (pos.get(&r.id), r.parent_id.and_then(|id| pos.get(&id)))
            {
                painter.line_segment(
                    [parent_pos, child_pos],
                    Stroke::new(
                        if ancestry.contains(&r.id) {
                            1.8_f32
                        } else {
                            0.7_f32
                        },
                        if ancestry.contains(&r.id) {
                            Color32::from_rgb(199, 151, 255)
                        } else {
                            Color32::from_rgba_unmultiplied(118, 90, 170, 78)
                        },
                    ),
                );
            }
        }
        for r in &records {
            let Some(&p) = pos.get(&r.id) else {
                continue;
            };
            let c = if self.selected_id == Some(r.id) {
                Color32::WHITE
            } else if ancestry.contains(&r.id) {
                Color32::from_rgb(201, 160, 255)
            } else if r.death_tick.is_none() {
                Color32::from_rgb(95, 226, 188)
            } else if r.parent_id.is_none() {
                Color32::from_rgb(190, 124, 255)
            } else {
                Color32::from_rgb(105, 97, 129)
            };
            painter.circle_filled(
                p,
                if self.selected_id == Some(r.id) {
                    4.5
                } else {
                    2.6
                },
                c,
            );
            if self.selected_id == Some(r.id) {
                painter.text(
                    p + Vec2::new(6.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    format!("{}", r.id),
                    FontId::monospace(9.0),
                    Color32::WHITE,
                );
            }
        }
        painter.text(
            Pos2::new((left + right) * 0.5, rect.bottom() - 12.0),
            egui::Align2::CENTER_BOTTOM,
            "birth tick →",
            FontId::monospace(10.0),
            Color32::from_rgb(158, 151, 177),
        );
        painter.text(
            rect.right_top() + Vec2::new(-18.0, 18.0),
            egui::Align2::RIGHT_TOP,
            "ULTRAVIOLET founder   ·   MINT living   ·   ASH deceased",
            FontId::monospace(9.5),
            Color32::from_rgb(150, 141, 168),
        );
        if let Some(cursor) = painter.ctx().pointer_hover_pos()
            && let Some((id, at)) = pos
                .iter()
                .filter(|(_, p)| p.distance(cursor) < 12.0)
                .min_by(|(_, a), (_, b)| a.distance(cursor).total_cmp(&b.distance(cursor)))
            && let Some(record) = self.sim.genealogy.iter().find(|r| r.id == *id)
        {
            painter.text(
                *at + Vec2::new(12.0, -12.0),
                egui::Align2::LEFT_BOTTOM,
                format!(
                    "ID {} · parent {:?} · born {} · death {:?}",
                    record.id, record.parent_id, record.birth_tick, record.death_tick
                ),
                FontId::monospace(11.0),
                Color32::WHITE,
            );
            if painter.ctx().input(|i| i.pointer.primary_clicked()) {
                self.selected_id = Some(*id);
            }
        }
    }

    fn draw_cognition(&self, painter: &egui::Painter, rect: Rect) {
        let color = Color32::from_rgb(209, 192, 247);
        let Some(brain) = self
            .sim
            .cognition
            .as_ref()
            .filter(|b| Some(b.owner) == self.selected_id)
        else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Create a Noctilucent cohort, select a specimen, then inspect Cognition.",
                FontId::proportional(16.0),
                color,
            );
            return;
        };
        if brain.decision_tick.is_none() {
            painter.text(rect.center(), egui::Align2::CENTER_CENTER,
                "No cognitive decision is recorded yet. Press STEP or RUN to observe actual inputs and outcomes.",
                FontId::proportional(15.0), color);
            return;
        }
        let left = rect.left() + 24.0;
        let top = rect.top() + 22.0;
        painter.text(
            Pos2::new(left, top),
            egui::Align2::LEFT_TOP,
            format!(
                "INNER SANCTUM · specimen {} · decision tick {:?} · chosen action {}",
                brain.owner, brain.decision_tick, brain.chosen_action
            ),
            FontId::monospace(12.0),
            color,
        );
        painter.text(
            Pos2::new(left, top + 25.0),
            egui::Align2::LEFT_TOP,
            format!(
                "Measured reward {:?} · contextual updates {} · prediction MSE {}",
                brain.measured_reward,
                brain.learning_updates,
                if brain.prediction_count == 0 {
                    "unmeasured".into()
                } else {
                    format!(
                        "{:.5}",
                        brain.squared_error_sum / brain.prediction_count as f64
                    )
                }
            ),
            FontId::monospace(11.0),
            color,
        );
        painter.text(
            Pos2::new(left, top + 43.0),
            egui::Align2::LEFT_TOP,
            format!(
                "Active modes: {:?} · predictions before update; displayed weights after update",
                self.sim
                    .cognition_config
                    .as_ref()
                    .map(|c| (c.memory, c.controller))
            ),
            FontId::monospace(9.0),
            color,
        );
        let column = (rect.width() - 48.0) / 5.0;
        for action in 0..5 {
            let x = left + action as f32 * column;
            painter.text(
                Pos2::new(x, top + 60.0),
                egui::Align2::LEFT_TOP,
                format!(
                    "ACTION {action}\nprediction {:+.3}",
                    brain.predictions[action]
                ),
                FontId::monospace(11.0),
                if action == usize::from(brain.chosen_action) {
                    Color32::from_rgb(103, 238, 211)
                } else {
                    color
                },
            );
            for (i, name) in crate::noctilucent::INPUT_NAMES.iter().enumerate() {
                let y = top + 105.0 + i as f32 * 34.0;
                painter.text(
                    Pos2::new(x, y),
                    egui::Align2::LEFT_TOP,
                    *name,
                    FontId::proportional(10.0),
                    color,
                );
                painter.text(
                    Pos2::new(x, y + 13.0),
                    egui::Align2::LEFT_TOP,
                    format!(
                        "x {:+.3} · w {:+.3}",
                        brain.inputs[action][i], brain.weights[action][i]
                    ),
                    FontId::monospace(10.0),
                    Color32::from_rgb(155, 185, 197),
                );
            }
        }
        let memory_top = top + 400.0;
        painter.text(Pos2::new(left,memory_top),egui::Align2::LEFT_TOP,
            format!("HIPPOCAMPUS · working {} · episodic {} · patterns {} · graph edges {}\nPersonal / social waking records retain original source and tick. Inferred and synthetic evidence are separate.\nPrediction is the learned reward estimate; measured reward is the actual previous decision outcome.",
                brain.memory.working.len(),brain.memory.episodes.len(),brain.memory.patterns.len(),brain.memory.edges.len()),FontId::monospace(10.5),color);
        let nodes: Vec<_> = brain
            .memory
            .episodes
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let p = Pos2::new(
                    left + 20.0
                        + i as f32 * (rect.width() - 90.0)
                            / brain.memory.episodes.len().max(1) as f32,
                    memory_top + 90.0,
                );
                (crate::hippocampus::Key::of(&e.memory), p, e)
            })
            .collect();
        for edge in &brain.memory.edges {
            if let (Some(a), Some(b)) = (
                nodes.iter().find(|n| n.0 == edge.from),
                nodes.iter().find(|n| n.0 == edge.to),
            ) {
                painter.line_segment(
                    [a.1, b.1],
                    Stroke::new(0.7_f32, Color32::from_rgba_unmultiplied(162, 113, 229, 95)),
                );
            }
        }
        for (key, p, e) in nodes {
            if brain.memory.working.contains(&key) {
                painter.circle_stroke(p, 9.0, Stroke::new(0.8_f32, Color32::WHITE));
            }
            painter.circle_filled(p, 3.0 + e.memory.salience * 3.0, cue_color(e.memory.cue));
            if painter
                .ctx()
                .pointer_hover_pos()
                .is_some_and(|cursor| cursor.distance(p) < 12.0)
            {
                painter.text(
                    p - Vec2::new(0.0, 14.0),
                    egui::Align2::CENTER_BOTTOM,
                    format!(
                        "source {} · tick {} · {:?} · {:?}",
                        e.memory.source_id, e.memory.created_tick, e.origin, e.memory.cue
                    ),
                    FontId::monospace(10.0),
                    Color32::WHITE,
                );
            }
        }
        for (i, pattern) in brain.memory.patterns.iter().enumerate() {
            let x = left + i as f32 * (rect.width() - 48.0) / 4.0;
            painter.text(
                Pos2::new(x, memory_top + 125.0),
                egui::Align2::LEFT_TOP,
                format!(
                    "PATTERN ({}, {}) · {:?}\n{} exact support observations",
                    pattern.x,
                    pattern.y,
                    pattern.cue,
                    pattern.support.len()
                ),
                FontId::monospace(10.0),
                color,
            );
        }
        if let Some(h) = self.sim.cognitive_history.last() {
            painter.text(rect.left_bottom()+Vec2::new(24.0,-14.0),egui::Align2::LEFT_BOTTOM,
                format!("Recorded tick {} · total food {:.3} · retained observations {} · births {} · deaths {} · history {}/512",h.tick,h.available_food,h.memories,h.births,h.deaths,self.sim.cognitive_history.len()),FontId::monospace(10.0),color);
        }
    }

    fn draw_chart(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        let labels = [
            "Population",
            "Mean energy",
            "Food collected",
            "Threat encounters",
            "Replay nodes",
            "Memory exchanges",
            "Shared sessions",
            "Shared participants",
        ];
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("LIVE TELEMETRY").color(Color32::from_rgb(184, 153, 235)));
            egui::ComboBox::from_id_salt("telemetry_metric")
                .selected_text(labels[self.telemetry_metric])
                .show_ui(ui, |ui| {
                    for (i, label) in labels.iter().enumerate() {
                        ui.selectable_value(&mut self.telemetry_metric, i, *label);
                    }
                });
            ui.small(format!(
                "Births {} · deaths {} · memories now {}",
                self.sim.stats.births, self.sim.stats.deaths, self.sim.memory_count
            ));
        });
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 163.0), Sense::hover());
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 6.0, Color32::from_rgb(9, 10, 17));
        let points = &self.sim.telemetry;
        if points.len() < 2 {
            p.text(
                rect.center() - Vec2::new(0.0, 12.0),
                egui::Align2::CENTER_CENTER,
                "Your ecosystem is ready. Press RUN or STEP to begin observation.",
                FontId::proportional(15.0),
                Color32::from_rgb(222, 214, 244),
            );
            p.text(rect.center() + Vec2::new(0.0, 15.0), egui::Align2::CENTER_CENTER,
                "Tick zero has no accumulated experiences or dreams. Starting is always your choice.",
                FontId::proportional(12.0), Color32::from_rgb(151, 143, 174));
            return;
        }
        let metric = self.telemetry_metric;
        let value = |v: &crate::model::TelemetryPoint| -> f64 {
            match metric {
                0 => f64::from(v.population),
                1 => f64::from(v.mean_energy),
                2 => v.food_units as f64,
                3 => v.threat_events as f64,
                4 => v.dream_nodes as f64,
                5 => v.exchange_copies as f64,
                6 => v.shared_dream_sessions as f64,
                _ => v.shared_dream_participants as f64,
            }
        };
        // Display retained historical samples across the entire run, including tick zero.
        let plot = rect.shrink2(Vec2::new(48.0, 24.0));
        let max = points.iter().map(&value).fold(0.0_f64, f64::max).max(1.0);
        let last_tick = points.last().map_or(1, |v| v.tick).max(1);
        let point = |v: &crate::model::TelemetryPoint| {
            Pos2::new(
                plot.left() + plot.width() * (v.tick as f64 / last_tick as f64) as f32,
                plot.bottom() - plot.height() * (value(v) / max) as f32,
            )
        };
        for i in 0..=2 {
            let y = plot.top() + plot.height() * i as f32 / 2.0;
            p.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(0.5_f32, Color32::from_rgb(36, 32, 51)),
            );
            p.text(
                Pos2::new(plot.left() - 8.0, y),
                egui::Align2::RIGHT_CENTER,
                format!("{:.1}", max * (1.0 - i as f64 / 2.0)),
                FontId::monospace(10.0),
                Color32::from_rgb(154, 146, 175),
            );
        }
        p.add(egui::Shape::line(
            points.iter().map(&point).collect(),
            Stroke::new(1.8_f32, Color32::from_rgb(111, 226, 212)),
        ));
        p.text(
            Pos2::new(plot.left(), rect.bottom() - 5.0),
            egui::Align2::LEFT_BOTTOM,
            "tick 0",
            FontId::monospace(10.0),
            Color32::GRAY,
        );
        p.text(
            Pos2::new(plot.right(), rect.bottom() - 5.0),
            egui::Align2::RIGHT_BOTTOM,
            format!(
                "tick {last_tick} · {} retained samples{}",
                points.len(),
                if metric >= 2 {
                    " · cumulative counts"
                } else {
                    ""
                }
            ),
            FontId::monospace(10.0),
            Color32::from_rgb(164, 153, 184),
        );
        if let Some(cursor) = response.hover_pos() {
            let tick = ((cursor.x - plot.left()) / plot.width()).clamp(0.0, 1.0) * last_tick as f32;
            if let Some(v) = points.iter().min_by(|a, b| {
                ((a.tick as f32 - tick).abs()).total_cmp(&(b.tick as f32 - tick).abs())
            }) {
                let at = point(v);
                p.line_segment(
                    [Pos2::new(at.x, plot.top()), Pos2::new(at.x, plot.bottom())],
                    Stroke::new(0.8_f32, Color32::from_rgb(156, 113, 222)),
                );
                p.circle_filled(at, 3.5, Color32::WHITE);
                response.on_hover_ui_at_pointer(|ui| {
                    ui.strong(format!(
                        "Tick {} · {} = {:.3}",
                        v.tick,
                        labels[metric],
                        value(v)
                    ));
                    ui.label(format!(
                        "Population {} · mean energy {:.3}",
                        v.population, v.mean_energy
                    ));
                    ui.label(format!(
                        "Food {} · threats {} · replay nodes {}",
                        v.food_units, v.threat_events, v.dream_nodes
                    ));
                    ui.label(format!(
                        "Shared sessions {} · participant appearances {}",
                        v.shared_dream_sessions, v.shared_dream_participants
                    ));
                    ui.small("Measured retained sample; no values interpolated between samples.");
                });
            }
        }
    }

    fn selected(&self) -> Option<&crate::model::Organism> {
        let id = self.selected_id?;
        self.sim.population.iter().find(|o| o.id == id)
    }

    fn select_nearest(&mut self, rect: Rect, pointer: Pos2) {
        let points = projected_positions(
            &self.sim,
            &self.organism_motion,
            rect,
            self.dimension,
            self.yaw,
            self.pitch,
            self.zoom,
        );
        self.selected_id = points
            .iter()
            .filter_map(|(idx, pos, _)| {
                let d = pos.distance(pointer);
                (d < 14.0).then_some((d, self.sim.population[*idx].id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|x| x.1);
    }
}

impl eframe::App for OneiricApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let started = Instant::now();
        Self::theme(ctx);
        let now = Instant::now();
        let interval = (now - self.last_update).as_secs_f32();
        let dt = interval.clamp(0.0, 0.1);
        self.last_update = now;
        if interval > 0.0001 && interval < 1.0 {
            let frame_ms = interval * 1000.0;
            self.recent_frame_ms.push_back(frame_ms);
            if self.recent_frame_ms.len() > 120 {
                self.recent_frame_ms.pop_front();
            }
            self.fps = 1000.0
                / (self.recent_frame_ms.iter().sum::<f32>() / self.recent_frame_ms.len() as f32)
                    .max(0.1);
        }
        self.poll_worker();
        self.poll_experiment();
        self.organism_motion.advance(dt, self.running);
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
            self.cinema = !self.cinema;
        }
        if !self.cinema {
            self.topbar(ctx);
            self.left_controls(ctx);
        }
        self.draw_main(ctx, dt);
        self.ridge_evidence(ctx);
        if self.cinema && self.view != View::Waking {
            let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("cinema_hint"));
            ctx.layer_painter(layer).text(
                ctx.screen_rect().right_top() + Vec2::new(-20.0, 12.0),
                egui::Align2::RIGHT_TOP,
                "F9 · restore instruments",
                FontId::monospace(10.0),
                Color32::from_rgb(213, 205, 235),
            );
        }
        if self.running {
            self.accumulator = (self.accumulator + dt * self.speed).min(4.0);
            let steps = self.accumulator.floor() as u8;
            if steps > 0 && self.submit(WorldCommand::Advance(steps)) {
                self.accumulator -= f32::from(steps);
            }
        }
        if self.sim.focus != self.selected_id {
            self.submit(WorldCommand::Inspect);
        }
        self.render_ms = started.elapsed().as_secs_f32() * 1000.0;
        if let Some(mut profile) = self.profile.take() {
            match profile.sample(
                self.render_ms,
                ctx,
                self.sim.tick,
                self.sim.population.len(),
            ) {
                Ok(false) => {
                    self.profile = Some(profile);
                    ctx.request_repaint_after(Duration::from_secs(1));
                }
                Ok(true) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                Err(error) => {
                    eprintln!("Native measurement failed: {error:#}");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
        self.recent_update_ms.push_back(self.render_ms);
        if self.recent_update_ms.len() > 120 {
            self.recent_update_ms.pop_front();
        }
        let mut profile = [0.0_f32; 120];
        let n = self.recent_update_ms.len();
        for (dest, value) in profile.iter_mut().zip(self.recent_update_ms.iter()) {
            *dest = *value;
        }
        let window = &mut profile[..n];
        self.update_p95_ms = *window
            .select_nth_unstable_by(n * 95 / 100, f32::total_cmp)
            .1;
        if self.running
            || self.worker.busy()
            || self.experiment_rx.is_some()
            || (self.motion
                && (self.dimension == Dimension::Aetherium && self.view == View::Waking
                    || self.view == View::Memory))
        {
            ctx.request_repaint_after(Duration::from_millis(7));
        }
    }
}

/// A stable single-line instrument: values cannot change layout height or column widths.
fn instrument_row(ui: &mut egui::Ui, name: &str, value: &str) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
    let split = rect.left() + width * 0.58;
    ui.painter()
        .with_clip_rect(Rect::from_min_max(
            rect.min,
            Pos2::new(split - 4.0, rect.bottom()),
        ))
        .text(
            rect.left_center(),
            egui::Align2::LEFT_CENTER,
            name,
            FontId::proportional(11.0),
            Color32::from_rgb(169, 159, 192),
        );
    ui.painter()
        .with_clip_rect(Rect::from_min_max(Pos2::new(split, rect.top()), rect.max))
        .text(
            rect.right_center(),
            egui::Align2::RIGHT_CENTER,
            value,
            FontId::monospace(11.0),
            Color32::from_rgb(226, 219, 242),
        );
    response.on_hover_text(format!("{name}: {value}"));
}

fn shared_mode_name(mode: SharedMode) -> &'static str {
    match mode {
        SharedMode::Replay => "Group: historical trace replay",
        SharedMode::SharedHabitat => "Group: shared habitat",
        SharedMode::IsolatedRooms => "Group: full-size isolated rooms",
        SharedMode::PartitionedRooms => "Group: partitioned supply",
        SharedMode::ExchangeControl => "Group: direct exchange control",
    }
}

fn dream_mode_name(mode: DreamMode) -> &'static str {
    match mode {
        DreamMode::Replay => "Solo: archived trace replay",
        DreamMode::Neutral => "Solo: neutral dream habitat",
        DreamMode::Counterfactual => "Solo: counterfactual habitat",
    }
}

fn flag(ui: &mut egui::Ui, label: &str, on: bool) {
    ui.label(
        egui::RichText::new(if on {
            format!("● {label}")
        } else {
            format!("○ {label}")
        })
        .size(9.5)
        .color(if on {
            Color32::from_rgb(105, 226, 196)
        } else {
            Color32::from_rgb(132, 127, 147)
        }),
    );
}
fn cue_color(c: crate::model::Cue) -> Color32 {
    match c {
        crate::model::Cue::Resource => Color32::from_rgb(79, 226, 184),
        crate::model::Cue::Threat => Color32::from_rgb(255, 91, 124),
        crate::model::Cue::Scarcity => Color32::from_rgb(255, 188, 87),
        crate::model::Cue::Social => Color32::from_rgb(178, 116, 255),
    }
}
fn cue_name(c: crate::model::Cue) -> &'static str {
    match c {
        crate::model::Cue::Resource => "resource",
        crate::model::Cue::Threat => "threat",
        crate::model::Cue::Scarcity => "scarcity",
        crate::model::Cue::Social => "social",
    }
}

fn projected_positions(
    sim: &Snapshot,
    motion: &crate::creature::Motion,
    rect: Rect,
    dimension: Dimension,
    yaw: f32,
    pitch: f32,
    zoom: f32,
) -> Vec<(usize, Pos2, f32)> {
    let w = sim.world.width as f32;
    let h = sim.world.height as f32;
    let cx = rect.center().x;
    let cy = rect.center().y + 8.0;
    let scale = rect.width().min(rect.height()) * 0.72 / w.max(h) * zoom;
    let mut points: Vec<_> = sim
        .population
        .iter()
        .enumerate()
        .map(|(i, o)| {
            let position = motion.pose(o, Vec2::new(w, h)).position;
            if dimension == Dimension::TwoD {
                return (i, rect.min + position / Vec2::new(w, h) * rect.size(), 0.0);
            }
            let x = position.x - w * 0.5;
            let y = position.y - h * 0.5;
            let (sx, sy, depth) = match dimension {
                Dimension::TwoD | Dimension::Aetherium => (x, y, 0.0),
                Dimension::ThreeD => {
                    let rx = x * yaw.cos() - y * yaw.sin();
                    let ry = x * yaw.sin() + y * yaw.cos();
                    let z = (o.energy - 4.0) * 0.23;
                    let sy = ry * pitch.cos() - z * pitch.sin();
                    let depth = ry * pitch.sin() + z * pitch.cos();
                    let perspective = (1.0 + depth / (w.max(h) * 2.3)).clamp(0.55, 1.45);
                    (rx * perspective, sy * perspective, depth)
                }
            };
            (i, Pos2::new(cx + sx * scale, cy + sy * scale), depth)
        })
        .collect();
    points.sort_by(|a, b| a.2.total_cmp(&b.2));
    points
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    fn anchors(app: &mut OneiricApp, ctx: &egui::Context) -> Vec<(String, f32)> {
        let output = ctx.run(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 1020.0))),
                ..Default::default()
            },
            |ctx| {
                OneiricApp::theme(ctx);
                app.left_controls(ctx);
            },
        );
        output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(t)
                    if [
                        "Field packet",
                        "Organisms",
                        "Memory traces",
                        "UI preparation",
                    ]
                    .contains(&t.galley.text()) =>
                {
                    Some((t.galley.text().to_owned(), t.pos.y))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn run_cache_invalidation_and_growing_counters_do_not_move_side_instruments() {
        let options = crate::observe_profile::Options::default();
        let sim = Simulation::new(RunConfig::default(), FACTORIAL_ARMS[7]).unwrap();
        let (worker, snapshot) = Worker::spawn(sim).unwrap();
        let mut app = OneiricApp::from_worker(&options, worker, snapshot, true, None);
        let ctx = egui::Context::default();
        app.field = Some(Arc::new(Field::new(&app.sim.world, 1, Quality::Balanced)));
        app.field_packet_bytes = app.field.as_ref().unwrap().upload_bytes();
        // Let egui settle its first-pass font and scroll measurements.
        anchors(&mut app, &ctx);
        let before = anchors(&mut app, &ctx);
        assert_eq!(before.len(), 4);
        app.running = true;
        app.sim.tick = 100_000;
        app.sim.memory_count = 999_999;
        app.sim.stats.dream_nodes = 10_000_000;
        app.fps = 144.0;
        app.render_ms = 100.0;
        // This is the exact state between poll_worker and draw_aetherium at each tick.
        app.field = None;
        let invalidated = anchors(&mut app, &ctx);
        assert_eq!(before, invalidated);
        app.field = Some(Arc::new(Field::new(&app.sim.world, 2, Quality::Balanced)));
        assert_eq!(before, anchors(&mut app, &ctx));
    }
}

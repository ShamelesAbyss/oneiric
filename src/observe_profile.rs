//! Explicitly requested native measurement runs. UI timing is not presentation/GPU timing.
use std::{io::Write, path::PathBuf, time::Instant};

#[derive(Clone, clap::Args)]
pub struct Options {
    #[arg(long, default_value_t = 64)]
    pub population: usize,
    /// Open a separately versioned cognitive checkpoint, paused.
    #[arg(long)]
    pub cognitive_checkpoint: Option<PathBuf>,
    /// Native viewport size in logical points; actual physical size is recorded in the report.
    #[arg(long, default_value_t = 1600, value_parser = clap::value_parser!(u32).range(1120..=7680))]
    pub width: u32,
    #[arg(long, default_value_t = 1020, value_parser = clap::value_parser!(u32).range(760..=4320))]
    pub height: u32,
    #[arg(long, default_value = "balanced", value_parser = ["low", "balanced", "high"])]
    pub quality: String,
    /// Advance a newly initialized disposable ecosystem; the ordinary launch remains paused.
    #[arg(long)]
    pub active: bool,
    #[arg(long)]
    pub no_motion: bool,
    /// Write an exclusive measurement report, then close this observatory window.
    #[arg(long)]
    pub profile_output: Option<PathBuf>,
    #[arg(long, default_value_t = 10, value_parser = clap::value_parser!(u16).range(1..=300))]
    pub seconds: u16,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            population: 64,
            cognitive_checkpoint: None,
            width: 1600,
            height: 1020,
            quality: "balanced".into(),
            active: false,
            no_motion: false,
            profile_output: None,
            seconds: 10,
        }
    }
}

pub(crate) struct Profile {
    options: Options,
    start: Instant,
    samples: Vec<f32>,
    adapter: String,
}

impl Profile {
    pub fn new(options: Options, adapter: String) -> Option<Self> {
        options.profile_output.as_ref()?;
        Some(Self {
            options,
            adapter,
            start: Instant::now(),
            samples: Vec::new(),
        })
    }

    pub fn sample(
        &mut self,
        ms: f32,
        ctx: &eframe::egui::Context,
        tick: u64,
        living: usize,
    ) -> anyhow::Result<bool> {
        self.samples.push(ms);
        if self.start.elapsed().as_secs_f32() < f32::from(self.options.seconds) {
            return Ok(false);
        }
        let mean = self.samples.iter().sum::<f32>() / self.samples.len().max(1) as f32;
        self.samples.sort_by(f32::total_cmp);
        let p95 = self.samples[self.samples.len() * 95 / 100];
        let size = ctx.screen_rect().size() * ctx.pixels_per_point();
        let report = serde_json::json!({
            "measurement": "native UI preparation, excludes GPU and presentation timing",
            "adapter": self.adapter, "model_version": crate::MODEL_VERSION,
            "founders": self.options.population, "active": self.options.active,
            "ambient_motion": !self.options.no_motion, "quality": self.options.quality,
            "physical_content_size": [size.x, size.y], "pixels_per_point": ctx.pixels_per_point(),
            "wall_seconds": self.start.elapsed().as_secs_f64(), "ui_updates": self.samples.len(),
            "ui_prepare_mean_ms": mean, "ui_prepare_p95_ms": p95,
            "final_tick": tick, "living": living, "gpu_time_ms": null, "presentation_fps": null
        });
        let path = self
            .options
            .profile_output
            .as_ref()
            .expect("profile output");
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?;
        serde_json::to_writer_pretty(&mut file, &report)?;
        file.write_all(b"\n")?;
        Ok(true)
    }
}

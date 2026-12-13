use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::collections::VecDeque;

pub const ACTION_COUNT: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cue {
    Resource,
    Threat,
    Scarcity,
    Social,
}

impl Cue {
    pub fn symbol_code(self) -> u16 {
        match self {
            Self::Resource => 1,
            Self::Threat => 2,
            Self::Scarcity => 3,
            Self::Social => 4,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DreamNode {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub organism_id: u64,
    pub memory_id: u64,
    pub tick: u64,
    pub cue: Cue,
    pub action: u8,
    pub valence: f32,
    pub symbol: u16,
    pub depth: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SharedDreamFragment {
    /// Group member whose stored trace entered this shared scene.
    pub contributor_id: u64,
    /// Original trace provenance; it may differ from the current contributor.
    pub source_id: u64,
    pub memory_id: u64,
    pub cue: Cue,
    pub action: u8,
    pub valence: f32,
    pub salience: f32,
    pub symbol: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SharedDreamSession {
    pub id: u64,
    pub tick: u64,
    pub participant_ids: Vec<u64>,
    pub fragments: Vec<SharedDreamFragment>,
    pub learning_applied: bool,
}

/// Local waking observation immediately before the agent's own action consequences.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WakingObservation {
    pub x: u16,
    pub y: u16,
    pub food: f32,
    pub hazard: f32,
}

impl WakingObservation {
    pub(crate) fn valid(self, cfg: &RunConfig) -> bool {
        self.x < cfg.world_width
            && self.y < cfg.world_height
            && (0.0..=1.0).contains(&self.food)
            && (0.0..=0.2).contains(&self.hazard)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Memory {
    pub id: u64,
    pub cue: Cue,
    /// Relative action index: stay, north, east, south, west.
    pub action: u8,
    /// Programmed reward proxy, not a felt emotion.
    pub valence: f32,
    pub salience: f32,
    pub created_tick: u64,
    pub observation: Option<WakingObservation>,
    pub source_id: u64,
    pub symbol: u16,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Genome {
    pub exploration: f32,
    pub risk_sensitivity: f32,
    pub sociality: f32,
    pub learning_rate: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Organism {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub x: u16,
    pub y: u16,
    pub energy: f32,
    pub age: u32,
    pub genome: Genome,
    pub memories: VecDeque<Memory>,
    pub q_values: [f32; ACTION_COUNT],
    pub last_action: u8,
    pub waking_action_counts: [u32; ACTION_COUNT],
    pub food_collected: u32,
    pub threats_encountered: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LineageRecord {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub birth_tick: u64,
    pub death_tick: Option<u64>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Treatment {
    pub dreams: bool,
    pub exchange: bool,
    pub learning: bool,
    #[serde(default)]
    pub shared_dreams: bool,
    #[serde(default = "default_trace_storage")]
    pub trace_storage: bool,
}

fn default_trace_storage() -> bool {
    true
}

/// Mechanisms eligible to execute; actual use still depends on memories, contacts and timing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct ActiveMechanisms {
    pub trace_storage: bool,
    pub reward_learning: bool,
    pub trace_recall: bool,
    pub waking_exchange: bool,
    pub solo_replay: bool,
    pub solo_replay_updates: bool,
    pub shared_scene: bool,
    pub shared_scene_updates: bool,
}

impl Treatment {
    pub const fn active(self) -> ActiveMechanisms {
        let solo_replay = self.trace_storage && self.dreams;
        let shared_scene = solo_replay && self.shared_dreams;
        ActiveMechanisms {
            trace_storage: self.trace_storage,
            reward_learning: self.learning,
            trace_recall: self.trace_storage && self.learning,
            waking_exchange: self.trace_storage && self.exchange,
            solo_replay,
            solo_replay_updates: solo_replay && self.learning,
            shared_scene,
            shared_scene_updates: shared_scene && self.learning,
        }
    }

    pub fn code(self) -> &'static str {
        let existing_code = match (
            self.dreams,
            self.exchange,
            self.learning,
            self.shared_dreams,
        ) {
            (false, false, false, false) => "awake-isolated-no-learning",
            (false, false, true, false) => "awake-isolated-learning",
            (false, true, false, false) => "awake-exchange-no-learning",
            (false, true, true, false) => "awake-exchange-learning",
            (true, false, false, false) => "dream-isolated-no-learning",
            (true, false, true, false) => "dream-isolated-learning",
            (true, true, false, false) => "dream-exchange-no-learning",
            (true, true, true, false) => "dream-exchange-learning",
            (false, false, false, true) => "awake-isolated-no-learning-shared-dream",
            (false, false, true, true) => "awake-isolated-learning-shared-dream",
            (false, true, false, true) => "awake-exchange-no-learning-shared-dream",
            (false, true, true, true) => "awake-exchange-learning-shared-dream",
            (true, false, false, true) => "dream-isolated-no-learning-shared-dream",
            (true, false, true, true) => "dream-isolated-learning-shared-dream",
            (true, true, false, true) => "dream-exchange-no-learning-shared-dream",
            (true, true, true, true) => "dream-exchange-learning-shared-dream",
        };
        if self.trace_storage {
            return existing_code;
        }
        match existing_code {
            "awake-isolated-no-learning" => "awake-isolated-no-learning-no-trace-memory",
            "awake-isolated-learning" => "awake-isolated-learning-no-trace-memory",
            "awake-exchange-no-learning" => "awake-exchange-no-learning-no-trace-memory",
            "awake-exchange-learning" => "awake-exchange-learning-no-trace-memory",
            "dream-isolated-no-learning" => "dream-isolated-no-learning-no-trace-memory",
            "dream-isolated-learning" => "dream-isolated-learning-no-trace-memory",
            "dream-exchange-no-learning" => "dream-exchange-no-learning-no-trace-memory",
            "dream-exchange-learning" => "dream-exchange-learning-no-trace-memory",
            "awake-isolated-no-learning-shared-dream" => {
                "awake-isolated-no-learning-shared-dream-no-trace-memory"
            }
            "awake-isolated-learning-shared-dream" => {
                "awake-isolated-learning-shared-dream-no-trace-memory"
            }
            "awake-exchange-no-learning-shared-dream" => {
                "awake-exchange-no-learning-shared-dream-no-trace-memory"
            }
            "awake-exchange-learning-shared-dream" => {
                "awake-exchange-learning-shared-dream-no-trace-memory"
            }
            "dream-isolated-no-learning-shared-dream" => {
                "dream-isolated-no-learning-shared-dream-no-trace-memory"
            }
            "dream-isolated-learning-shared-dream" => {
                "dream-isolated-learning-shared-dream-no-trace-memory"
            }
            "dream-exchange-no-learning-shared-dream" => {
                "dream-exchange-no-learning-shared-dream-no-trace-memory"
            }
            "dream-exchange-learning-shared-dream" => {
                "dream-exchange-learning-shared-dream-no-trace-memory"
            }
            _ => unreachable!("all four-factor treatment codes are explicitly mapped"),
        }
    }
}

const fn treatment(
    dreams: bool,
    exchange: bool,
    learning: bool,
    shared_dreams: bool,
    trace_storage: bool,
) -> Treatment {
    Treatment {
        dreams,
        exchange,
        learning,
        shared_dreams,
        trace_storage,
    }
}

/// Full nominal 2×2×2×2×2 set; the original 16 trace-storage arms keep their order.
pub const FACTORIAL_ARMS: [Treatment; 32] = [
    treatment(false, false, false, false, true),
    treatment(false, false, true, false, true),
    treatment(false, true, false, false, true),
    treatment(false, true, true, false, true),
    treatment(true, false, false, false, true),
    treatment(true, false, true, false, true),
    treatment(true, true, false, false, true),
    treatment(true, true, true, false, true),
    treatment(false, false, false, true, true),
    treatment(false, false, true, true, true),
    treatment(false, true, false, true, true),
    treatment(false, true, true, true, true),
    treatment(true, false, false, true, true),
    treatment(true, false, true, true, true),
    treatment(true, true, false, true, true),
    treatment(true, true, true, true, true),
    treatment(false, false, false, false, false),
    treatment(false, false, true, false, false),
    treatment(false, true, false, false, false),
    treatment(false, true, true, false, false),
    treatment(true, false, false, false, false),
    treatment(true, false, true, false, false),
    treatment(true, true, false, false, false),
    treatment(true, true, true, false, false),
    treatment(false, false, false, true, false),
    treatment(false, false, true, true, false),
    treatment(false, true, false, true, false),
    treatment(false, true, true, true, false),
    treatment(true, false, false, true, false),
    treatment(true, false, true, true, false),
    treatment(true, true, false, true, false),
    treatment(true, true, true, true, false),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunConfig {
    pub seed: u64,
    pub ticks: u64,
    pub population: usize,
    pub world_width: u16,
    pub world_height: u16,
    pub memory_capacity: usize,
    pub dream_interval: u64,
    pub exchange_interval: u64,
    pub recursion_depth: u8,
    pub dream_node_budget: usize,
    pub render_instance_budget: usize,
    pub dream_mode: crate::counterfactual::DreamMode,
    pub shared_mode: crate::collective::SharedMode,
    pub nest_mode: crate::nested::NestMode,
    pub nest_budget: u8,
    pub nest_depth: u8,
}

impl Default for RunConfig {
    fn default() -> Self {
        Self {
            seed: 44_041,
            ticks: 1_000,
            population: 64,
            world_width: 48,
            world_height: 48,
            memory_capacity: 32,
            dream_interval: 12,
            exchange_interval: 8,
            recursion_depth: 3,
            dream_node_budget: 48,
            render_instance_budget: 8_192,
            dream_mode: Default::default(),
            shared_mode: Default::default(),
            nest_mode: Default::default(),
            nest_budget: 24,
            nest_depth: 3,
        }
    }
}

pub const MAX_INITIAL_POPULATION: usize = 512;
pub const MAX_TICKS: u64 = 10_000_000;

impl RunConfig {
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            (1..=MAX_INITIAL_POPULATION).contains(&self.population),
            "starting population must be between 1 and {MAX_INITIAL_POPULATION}"
        );
        anyhow::ensure!(
            self.world_width >= 4 && self.world_height >= 4,
            "world dimensions must be at least 4x4"
        );
        anyhow::ensure!(
            self.world_width <= 512 && self.world_height <= 512,
            "world dimensions are limited to 512x512"
        );
        anyhow::ensure!(
            self.ticks <= MAX_TICKS,
            "tick count exceeds the safety limit"
        );
        anyhow::ensure!(
            self.memory_capacity <= 512,
            "memory capacity exceeds the safety limit"
        );
        anyhow::ensure!(
            (1..=16).contains(&self.recursion_depth),
            "recursion depth must be between 1 and 16"
        );
        anyhow::ensure!(
            (1..=16_384).contains(&self.dream_node_budget),
            "dream node budget must be between 1 and 16384"
        );
        anyhow::ensure!(
            (1..=262_144).contains(&self.render_instance_budget),
            "render budget must be between 1 and 262144"
        );
        anyhow::ensure!(
            (1..=8).contains(&self.nest_depth),
            "nested depth must be between 1 and 8"
        );
        anyhow::ensure!(
            self.nest_budget <= crate::nested::MAX_BUDGET,
            "nested decision budget exceeds 64"
        );
        anyhow::ensure!(
            self.nest_mode == crate::nested::NestMode::Off
                || (self.dream_mode != crate::counterfactual::DreamMode::Replay
                    && self.nest_budget as usize >= 2 * crate::nested::CHILD_HORIZON),
            "nested trials require executable solo dreaming and a budget of at least 8 decisions"
        );
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SimStats {
    pub births: u64,
    pub deaths: u64,
    /// The first terminal tick, retained even if sampling policies change later.
    pub extinction_tick: Option<u64>,
    pub food_units: u64,
    pub threat_events: u64,
    pub dream_sessions: u64,
    pub dream_nodes: u64,
    pub recursive_nodes: u64,
    pub executable_scenes: u64,
    pub executable_steps: u64,
    pub scene_consolidations: u64,
    pub exchange_copies: u64,
    pub shared_dream_sessions: u64,
    pub shared_dream_participants: u64,
    pub shared_dream_fragments: u64,
    pub collective_scenes: u64,
    pub collective_steps: u64,
    pub collective_contested_cells: u64,
    pub collective_trace_transfers: u64,
    pub collective_consolidations: u64,
    pub nested_trials: u64,
    pub nested_layers: u64,
    pub nested_decisions: u64,
    pub nested_consolidations: u64,
    pub symbol_counts: BTreeMap<u16, u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TelemetryPoint {
    pub tick: u64,
    pub population: u32,
    pub mean_energy: f32,
    pub food_units: u64,
    pub threat_events: u64,
    pub dream_nodes: u64,
    pub exchange_copies: u64,
    #[serde(default)]
    pub shared_dream_sessions: u64,
    #[serde(default)]
    pub shared_dream_participants: u64,
}

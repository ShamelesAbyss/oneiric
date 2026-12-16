# Architecture

## Runtime components

ONEIRIC is a Rust application with a deterministic simulation core and native visualization shell. With no command, it starts the WGPU-backed observatory. Batch experiments use the same library without creating a window.

| Module | Responsibility | Deterministic state? |
| --- | --- | --- |
| `model.rs` | Versioned organisms, genomes, cues, memories, replay nodes, shared sessions, lineages, controls, configuration, and telemetry. | Yes; serialized. |
| `rng.rs` | SplitMix64 generator and semantic-coordinate seed derivation. | Yes. |
| `world.rs` | Toroidal resource and hazard layers, including keyed regrowth. | Yes; serialized. |
| `memory.rs` | Event encoding, cue-matched recall, salience decay, and provenance-preserving transfer. | Yes. |
| `dream.rs` | Memory-fragment replay with parent links, depth limit, and node budget. | Yes. |
| `shared_dream.rs` | Deterministic spatial grouping, provenance-bearing scene fragments, and optional policy updates. | Yes; bounded and serialized through simulation state. |
| `sim.rs` | Ordered tick phases, parallel policy evaluation, energy transitions, ecology, dream operations, reproduction, and telemetry. | Yes. |
| `experiment.rs` | Matched-seed 32-arm conditions, outcome summaries, and terminal states. | Outcome fields and final states are deterministic; runtime is not. |
| `persistence.rs` | Atomic JSON checkpoint/archive writes and version checks. | Yes; durable. |
| `observatory.rs` | Renderer-neutral instance accounting, food-fleck counts, and SVG population history. | Yes, given archived data. |
| `gui.rs` | eframe controls and native WGPU observation views. | Rendering is read-only with respect to the engine. |

## Tick order

A simulation tick proceeds as follows:

1. Each living organism selects an action using the same immutable world snapshot. Rayon returns results in indexed input order.
2. The engine applies movement, food consumption, hazard events, energy cost, memory encoding, and waking policy updates in population order.
3. Organisms that reach zero energy or the age limit are removed and receive a death timestamp in the lineage table.
4. At configured dream intervals, eligible organisms replay stored traces. Executed traces append to the bounded persistent replay history.
5. When both dreaming and shared dreams are enabled, eligible nearby organisms are grouped in stable ID order. Bounded fragments are recorded separately from waking memory. If learning is enabled, shared fragments update participant action values.
6. At configured exchange intervals, each receiver considers nearby donors. Ties sort by distance and stable organism ID; transferred memories retain their original source ID.
7. Every thirtieth tick, eligible parents may reproduce. Child IDs increase monotonically, parent IDs are stored, and mutation uses a keyed random stream.
8. Food regrows from a cell-keyed stream, then telemetry is recorded.

When trace storage is disabled, event encoding, recall, replay, exchange, and shared-scene composition are inert. The immediate reward-driven Q update remains active when the learning factor is enabled. Validation rejects a trace-storage-off state containing episodic memories.

The population cap is four times the initial cohort. Replay history retains at most `100,000` nodes. Shared-scene composition caps at `1,024` sessions per dream interval, four participants per session, and the configured dream-node budget per session. Shared-session history retains at most `20,000` sessions. Memory capacity is configured per organism. These are implementation bounds, not estimates of biological or optimal compute requirements.

## Randomness and parallelism

The generator is SplitMix64 (`oneiric-splitmix64-v1`). A draw stream derives from the master seed, tick, stable entity ID, and semantic channel. Movement noise and hazard exposure use different channels. Worker scheduling cannot redirect one organism’s random draws to another.

Policy evaluation reads one world snapshot and returns one decision per organism. World and population mutations happen afterward in stable order. Spatial groups, candidate fragments, and archive data use stable ID and tie-breaking rules. The model avoids consequential unordered-map iteration; recurring symbol counts use an ordered map. Exact bitwise reproducibility is scoped to the same code and compatible Rust floating-point runtime. It is not promised across CPU architectures or compiler versions.

## WGPU observatory

eframe selects its WGPU renderer for the native application. The interface submits state-derived shapes. Food color represents tile quantity. Hazard marks represent tile hazard intensity. Organism markers use actual coordinates and energy. Food flecks are deterministic samples whose count depends on current tile food. They are a visual layer, not additional simulated resources. Perspective mode maps ecological coordinates and energy into a projected view.

The 2D and perspective views use the same simulation snapshot. Perspective camera yaw eases toward its target; drag changes orbit and wheel input adjusts zoom. The draw-instance slider caps submitted world-tile, fleck, and organism primitives. The GUI tracks frame duration and approximate frame rate from recent redraw intervals. Display synchronization, GPU capability, window size, and driver scheduling affect these diagnostics.

The renderer does not step ecology on the GPU. The CPU simulation is authoritative, and the WGPU device does not write world state. CI tests usually need no adapter or display. Native packaging verifies compilation, not physical GPU availability or visual behavior on a desktop.

The observatory provides waking-world, individual replay, shared-scene, memory-network, and lineage views. The shared-scene view filters saved sessions by selected participant and displays actual session timing, group size, fragment cues, salience, and learning status. It does not generate unrecorded scenes to fill the view.

## Persistence

A checkpoint envelope includes a schema version and model/RNG version tags. Simulation state contains configuration, treatment, tick, world layers, living population, genome and action values, bounded memories, cumulative statistics, replay nodes, shared sessions, lineage records, and telemetry. Writes go to a temporary sibling and are renamed after serialization and flush.

Experiment archives contain metadata plus each replicate’s treatment, outcome, full telemetry, and ending checkpoint state. The 32 treatment combinations share an initial seed within each replicate. Original 16 treatment names remain stable; the 16 appended arms disable episodic trace storage. Archives are JSON and remain inspectable. They can grow with run length, population, replay activity, and shared-scene volume.

## Platform boundaries

Core modules do not require a display, GPU, native window, or AI API. The GUI uses WGPU and is built for Linux and Windows by GitHub Actions. GPU drivers and system libraries remain host responsibilities. CI performs compilation and CPU tests; it does not assert that a physical GPU is available or visually validate the application on the runners.

## Noctilucent experimental boundary

The legacy `Simulation` schema and model identifier are preserved. A separate
`noctilucent::Lab` envelope uses `oneiric-noctilucent-hippocampus-prometheus-1` and
cognitive schema 1. It wraps the legacy ecology with keyed, read-only per-agent
policy residuals and owns additional memory/controller/history state. Calling the
legacy `step()` supplies no residual and executes the original arithmetic and RNG
order. Legacy and cognitive loaders reject the other envelope. No migration exists.

HIPPOCAMPUS keeps eight working keys, sixteen episodes, four patterns with four
exact support records each, and 96 graph edges by default. Thus at most 32 waking
observations are retained (duplicates between layers are possible), matching the
original trace cap; graph and parameter metadata are extra storage. All budgets
have fixed hard maxima. Temporal and spatial edges join retained actual records;
retrieval reads matching location/context and at most one graph hop. Strength uses
salience, age, repeated support and a bounded heuristic, not a calibrated probability.
Synthetic/inferred evidence has its own type and cannot become a waking observation.

PROMETHEUS is an eight-feature linear residual controller over the existing reactive
food/hazard prior. There are 40 weights, keyed initial values, normalized bounded
updates and explicit frozen-parameter controls. It has no neural-network dependency,
learned predictive habitat or sleep-pressure input. Prediction and measurement are
stored separately, with the decision tick and action. The inspector labels
pre-update predictions and current post-update weights. Learned parameters and
memories are not inherited by offspring.

The Lab retains a rolling 512-tick history of actual food, retained record and graph
counts, living-controller learning/error summaries, four genome means, population,
and cumulative births/deaths. This is a recent window, not reconstructed earlier
history. The native snapshot exposes at most 128 recent rows and one selected brain.
Full ancestral genomes, cognitive inheritance and event-rate histories remain later
milestones. The worker never repurposes a legacy checkpoint as cognitive state.

Storage clarification: the 32-record comparison is the policy-retrievable observation
budget. The experimental wrapper also retains the legacy waking trace ledger for
source compatibility and recording; hierarchical retrieval does not consult that
ledger in addition to its own store. These extra recording copies, graph metadata,
and parameters are real overhead, included in serialized-size/resource measurements.
The study does not claim matched resident bytes or matched CPU instruction counts.

Cognitive checkpoint I/O has its own 512 MiB hard byte budget; legacy checkpoint
I/O remains capped at 128 MiB. The new model fixes the underlying recording ledger
at 32 records per organism and admits only its awake-isolated learning treatment.
Other memory graph budgets are explicit in Config. Oversized or invalid writes fail
atomically without replacing the last valid checkpoint.

# ONEIRIC

![ONEIRIC mark](assets/oneiric-mark.svg)

**Experimental Artificial Dream Architecture**

ONEIRIC is a native Rust artificial-life laboratory. It simulates a resource-limited world, evolving foragers, bounded event memories, programmed offline replay, threat rehearsal, local memory exchange, and recurring event codes. The observatory renders the simulation state through an eframe WGPU backend. No external AI service is required.

The current build is an experimental software model, not a theory of biological sleep. “Dreaming” means a bounded algorithm that revisits and links stored event records. Emotional values are numeric reward proxies. Nothing in the model measures or establishes subjective experience or consciousness.

## Run the observatory

Rust 1.85 or newer is required. Windows and Linux are supported by the native dependency stack. A WGPU-capable adapter and a working desktop session are needed for the windowed observatory.

```bash
cargo run --release
```

The desktop application targets a 60 Hz redraw cadence. Simulation steps use a separate tick-rate accumulator, so rendering does not force simulation frequency. The live profiler reports observed frame time and approximate FPS; it does not promise a particular machine will sustain 60 FPS. The draw-instance budget can be lowered to cap work for food tiles, organisms, and visualization detail.

| Observatory view | State shown |
| --- | --- |
| **Waking world** | Actual food quantity and hazard intensity for each world tile, plus living organism positions and energy. The 3D orbit mode projects world coordinates and energy into a perspective view; drag to orbit and scroll to zoom. |
| **Dream structure** | Recorded replay nodes for the selected organism, including source memory, cue, action, parent link, tick, and recursion depth. A node appears only after the model executes that replay. |
| **Memory network** | The selected organism’s actual bounded memory records. Edges connect records with a shared cue or symbol; node size represents stored salience. |
| **Lineage** | Persisted founder, birth, parent, and death records. The graph distinguishes living and deceased descendants and highlights the selected organism. |

Select an organism in the waking view before opening its dream or memory view. `RUN`, `PAUSE`, `STEP`, and `RESET` control the active simulation. The speed slider changes simulation ticks per second without changing the paint loop. Checkpoints preserve world layers, organisms, memories, lineages, dream-node traces, telemetry, and counters.

## Run a batch experiment

The command-line interface runs the complete matched-seed 2×2×2 ablation without opening a window:

```bash
cargo run --release -- run \
  --seed 44041 --ticks 1000 --population 64 --replicates 5 \
  --output results/oneiric.json --svg results/population.svg
```

The eight arms independently toggle dreaming, memory exchange, and policy learning. Each replicate uses the same seed across all eight arms; later replicates derive distinct seeds from the requested master seed. The JSON archive records each arm’s full ending state and telemetry. The SVG is drawn from the recorded population trajectories. Runtime in microseconds is provided for profiling only; it is not deterministic and is not an ecological outcome.

The observatory can run one matched-seed factorial comparison in a background worker while the current simulation remains interactive. The CLI supports longer multi-replicate studies. Checkpoints can be initialized, resumed, or manipulated from the GUI:

```bash
cargo run --release -- init --seed 44041 --population 64 \
  --treatment dream-exchange-learning --output run.json
cargo run --release -- resume --input run.json --ticks 500 --output resumed.json
```

The supported treatment codes are `awake-isolated-no-learning`, `awake-isolated-learning`, `awake-exchange-no-learning`, `awake-exchange-learning`, `dream-isolated-no-learning`, `dream-isolated-learning`, `dream-exchange-no-learning`, and `dream-exchange-learning`.

## Model and scientific scope

The world is a torus with a food layer that regrows from a keyed deterministic random stream and a fixed hazard layer. Organisms move among five actions: stay or move one tile north, east, south, or west. Energy pays a basal cost, rises after food consumption, and falls after a hazard event. Reproduction occurs at fixed intervals under an energy threshold, with bounded mutation and a population cap. The exact update rules and equations are in [the mathematical model](docs/mathematical-model.md).

Every arm records bounded event memories. The learning factor controls whether event traces influence action selection and update action-value estimates. The dream factor controls offline replay at a fixed interval. During replay, the engine follows cue- or symbol-linked traces and may adjust learned action values. Threat traces apply a programmed negative risk update; the simulation then measures later outcomes rather than treating rehearsal as successful by definition. The exchange factor transfers the most recent eligible nearby trace between organisms, with provenance retained and salience reduced.

The current symbolic code is a transparent mapping from event cue and action. “Recurring symbols” count codes that appear at least three times in replay records. This is an operational pattern counter; it does not identify meaning. The lineage and memory structures are also explicit software data, not inferred internal states.

### Current research milestones

| Milestone | Implemented scope |
| --- | --- |
| HYPNOS | Toroidal resource/hazard ecology, energy economy, births, deaths, and environmental regrowth. |
| MNEMOSYNE | Cue-linked, salience-decaying bounded event memories; reward proxies; learned action values. |
| MORPHEUS | Deterministic memory-fragment replay, with serializable replay nodes and source links. |
| PHOBETOR | Programmed rehearsal of threat-tagged events and subsequent risk-policy influence when learning is enabled. |
| PHANTASOS | Bounded nearest-neighbor event exchange with source IDs and exchange counts. |
| OUROBOROS | Hard cap on recursion depth and replay nodes per organism per sleep interval. |
| MYTHOS | Count of recurring cue/action codes under an explicit threshold. |
| AWAKENING | Native WGPU-backed 2D/perspective observatory, organism selection, memory/dream/lineage views, checkpointing, live telemetry, and factorial comparison. |

This first implementation does **not** include held-out evaluation worlds, shuffled or yoked-transfer controls, a 3D mesh renderer, or formal statistical inference. Those are research extensions, not completed results. Reports describe the named simulation, seed, and measured metric; they should not be generalized to animals or minds.

## Architecture

```mermaid
flowchart LR
  Model[Versioned model types] --> Sim[Deterministic simulation]
  RNG[Keyed SplitMix64 streams] --> Sim
  World[World physics and resources] --> Sim
  Memory[Associative memory] --> Sim
  Dream[Bounded replay] --> Sim
  Sim --> Snapshot[Telemetry and provenance records]
  Snapshot --> UI[Native eframe observatory]
  UI --> GPU[WGPU raster backend]
  Snapshot --> Archive[Versioned JSON checkpoint/archive]
  Archive --> CLI[Headless factorial CLI]
  CLI --> SVG[Observed-data SVG plot]
```

The core simulation stores entities in stable vectors and performs read-only action selection in Rayon. Each action obtains random values from a seed keyed by `(master seed, tick, organism ID, semantic channel)`, not a worker-local generator. State updates, births, exchange tie-breaking, and telemetry are applied in stable order. This removes worker scheduling from random-number assignment; cross-platform floating-point bit identity is not promised.

The observatory and the batch engine share the same `Simulation` state. Rendering is observational: it cannot change the simulated world. eframe’s WGPU renderer rasterizes the scene and scientific interface. The current perspective view is a projected view of ecological coordinates and organism energy, not a GPU physics simulation.

![ONEIRIC architecture diagram](assets/architecture.png)

See [the architecture notes](docs/architecture.md) and [experiment protocol](docs/experimental-design.md) for module boundaries, formulas, controls, resource bounds, and limitations.

## Build, test, and benchmark

```bash
cargo fmt --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo bench --bench reproducibility
```

The benchmark uses four fixed seeds and prints state fingerprints alongside measured runtime. Identical seeds should yield identical state fingerprints within the same build/runtime mode; elapsed time will vary. Unit tests cover keyed randomness, world generation, memory capacity and decay, replay bounds, factorial coverage, seeded outcomes, and checkpoint round trips.

GitHub Actions verifies the Linux and Windows builds. Tagging a `v*` release produces a Windows x64 executable package and Linux x64 tarball, each with a SHA-256 sidecar. GPU drivers and adapters are supplied by the host system, not bundled in those archives.

## Project files

- `src/model.rs`, `world.rs`, `memory.rs`, `dream.rs`, and `sim.rs`: independently testable model subsystems.
- `src/experiment.rs`: eight-condition factorial experiments and outcome measures.
- `src/persistence.rs`: schema-checked checkpoints and archives.
- `src/gui.rs`: native interactive observatory using the WGPU renderer.
- `src/main.rs`: desktop default and headless `run`, `init`, and `resume` commands.
- `benches/reproducibility.rs`: fixed-seed benchmark and state fingerprints.
- `docs/`: mathematical model, architecture, and research protocol.
- `docs/brand/`: original identity guide, banner, and orbital emblem retained from the repository's foundational history.
- `HANDOFF.md`: current checkpoint and a short next-agent handoff.

## License

MIT. See [LICENSE](LICENSE).

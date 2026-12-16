# ONEIRIC

![ONEIRIC: The Dream Engine](docs/brand/oneiric-banner.svg)

**Experimental Artificial Dream Architecture**

ONEIRIC is a native Rust artificial-life laboratory. It simulates a resource-limited ecology, bounded event memories, offline replay, threat rehearsal, waking memory exchange, and group dream scenes assembled from nearby organisms’ memories. The eframe observatory uses WGPU rendering. No external AI service is required.

This is a programmed software model, not a theory of biological sleep. “Dreaming” means bounded operations over stored event records. Valence is a numeric reward proxy. The model does not measure subjective experience or consciousness.

[Reclamation audit and v0.3.0 baseline](docs/reclamation-baseline.md) · [Original visual identity](docs/brand/README.md) · [Morpheus dream laboratory](docs/morpheus-ascendant.md) · [Phantasos group habitats](docs/phantasos.md) · [Ouroboros nested habitats](docs/ouroboros.md) · [Aetherium GPU observatory](docs/aetherium-observatory.md) · [Paired held-out study](docs/scientific-method.md)

**Latest stable: [v0.7.0 | Noctilucent](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.7.0).**
[Windows x64 EXE](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.7.0/ONEIRIC-v0.7.0-windows-x64.exe) · [Windows x64 portable ZIP](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.7.0/ONEIRIC-v0.7.0-windows-x64.zip) · [Linux x64 tarball](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.7.0/ONEIRIC-v0.7.0-linux-x64.tar.gz) · [SHA-256 checksums](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.7.0/SHA256SUMS)

[Release notes](docs/releases/v0.7.0.md) · [Release manifest](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.7.0/release-manifest.json) · [Native acceptance checklist](docs/releases/native-acceptance.md)

**Research tools in Ridge Observatory:** [Evidence Ledger](docs/scientific-method.md) adds `audit-study` for archive validation and optional replay. [Yoked Chorus](docs/yoked-chorus.md) compares shared and partitioned dream habitats with direct memory transfer under matched decision budgets. [Chorus Observatory](docs/yoked-chorus.md#offline-observatory) adds `audit-chorus` and a standalone plot of the paired results. [Ridge Check](docs/research/ridge-confirmation.md) adds a held-out layout test, reproducible SVG and CSV evidence, and a read-only native Evidence Desk. The earlier [v0.4.0 Lucid Ascension](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.4.0) remains available.

## Noctilucent: experimental cognitive foundation

An opt-in, separately versioned model adds working, episodic and consolidated
memory, source-linked spatial/temporal associations, and a compact contextual
controller with inspectable inputs, parameters, predictions and measured reward.
Legacy behavior, checkpoints and research archives retain exact replay.

The registered six-arm study **does not establish a held-out performance benefit**:
all five pointwise 95% seed-block intervals include zero. Adaptive sleep, branching
predictive dreams, social trust and cognitive genetics remain later milestones.
See the [protocol](docs/research/noctilucent-protocol.md),
[results](docs/research/noctilucent-results.md), and [release notes](docs/releases/v0.7.0.md).

```sh
oneiric cognitive --population 64 --ticks 96 --output noctilucent.json
oneiric inspect-cognition --input noctilucent.json --organism 0
oneiric observe --cognitive-checkpoint noctilucent.json
```

The ordinary launch remains legacy. Use **Noctilucent · experimental cognition**
to explicitly start a new cohort; select a specimen and enter **Cognition / Inner
Sanctum**. Save first to keep the current world. Cognitive and legacy loaders reject
the other format; there is no silent checkpoint conversion.

## Living Dreamscape observatory

The evolving native observatory adds genome-derived segmented organisms, read-only
movement interpolation, measured Food/Hazard layers, detailed specimen inspection,
current genome histograms, eight inspectable telemetry series, pinned memory
provenance and selectable ancestry. Quality settings reduce body detail while
keeping the population visible. Starting the simulation remains an explicit action.

The RUN side-panel fix keeps the field-packet row present during texture refreshes
and gives live instruments fixed-height rows, preventing per-tick layout jumps.
See the [engineering audit and baseline](docs/living-dreamscape-audit.md) and
[observation controls and measurement scope](docs/aetherium-observatory.md).

![Living Dreamscape during RUN, with procedural organisms and stable instruments](docs/screenshots/living-dreamscape-run.png)

## Run the observatory

Rust 1.87 or newer is required. The native dependency stack supports Windows and Linux. The observatory needs a working desktop session and a WGPU-capable graphics adapter.

```bash
cargo run --release
```

Aetherium is the default WGPU habitat. Drag to pan, wheel toward a point to zoom, and click a specimen to inspect its history. **F9** switches between observation and instruments. The classic field and orbit views remain available. Simulation ticks stay on a separate bounded worker. The onscreen timings measure UI preparation and update cadence, not GPU frame time or a frame-rate guarantee.

| Observatory view | Data shown |
| --- | --- |
| **Waking world** | Actual food and hazard values, organism locations, and energy. Perspective orbit projects coordinates and energy into a 3D-like view; drag to orbit and scroll to zoom. |
| **Dream structure** | Executed replay nodes for the selected organism, with source memory, cue, action, parent link, tick, and recursion depth. |
| **Shared dreams** | Recorded group sessions the selected organism joined, participant count, memory fragments, and whether policy updates were applied. |
| **Memory network** | The selected organism’s stored traces. Edges connect records that share a cue or symbol; node size represents salience. |
| **Lineage** | Persisted birth, parent, and death records for founders and descendants. |

Select an organism in the waking view to inspect its dream, shared-dream, or memory records. `RUN`, `PAUSE`, `STEP`, and `RESET` control the active simulation. The speed slider changes simulation ticks per second without changing the paint loop. Checkpoints preserve world layers, organisms, memories, lineages, replay nodes, shared sessions, telemetry, and counters.

## Run a batch experiment

The headless command runs 32 matched-seed conditions across dreaming, waking memory exchange, experiential learning, shared dreams, and episodic trace storage:

```bash
cargo run --release -- run \
  --seed 44041 --ticks 1000 --population 64 --replicates 5 \
  --output results/oneiric.json --svg results/population.svg
```

Each replicate uses one seed across all arms. Later replicates derive distinct seeds from the master seed. The JSON archive stores each arm’s terminal state and telemetry. The SVG uses recorded population trajectories. Runtime microseconds are profiling data, not an ecological outcome.

Dreaming, waking exchange, and shared scenes require stored traces. Shared scenes also require dreaming. These dependencies make some treatment combinations structural-zero controls, so do not interpret the 32-arm table as five independent effects. Restrict shared-scene contrasts to arms with dreaming and trace storage enabled.

The observatory can run a matched-seed comparison in a background worker while the current simulation remains interactive. The CLI supports longer multi-replicate runs. Checkpoints can also be initialized or resumed:

```bash
cargo run --release -- init --seed 44041 --population 64 \
  --treatment dream-exchange-learning --output run.json
cargo run --release -- resume --input run.json --ticks 500 --output resumed.json
```

`init --treatment` accepts 32 exact codes. The first 16 preserve their original names and enable trace storage. The appended 16 disable trace storage:

```text
awake-isolated-no-learning
awake-isolated-learning
awake-exchange-no-learning
awake-exchange-learning
awake-isolated-no-learning-shared-dream
awake-isolated-learning-shared-dream
awake-exchange-no-learning-shared-dream
awake-exchange-learning-shared-dream
dream-isolated-no-learning
dream-isolated-learning
dream-exchange-no-learning
dream-exchange-learning
dream-isolated-no-learning-shared-dream
dream-isolated-learning-shared-dream
dream-exchange-no-learning-shared-dream
dream-exchange-learning-shared-dream
awake-isolated-no-learning-no-trace-memory
awake-isolated-learning-no-trace-memory
awake-exchange-no-learning-no-trace-memory
awake-exchange-learning-no-trace-memory
dream-isolated-no-learning-no-trace-memory
dream-isolated-learning-no-trace-memory
dream-exchange-no-learning-no-trace-memory
dream-exchange-learning-no-trace-memory
awake-isolated-no-learning-shared-dream-no-trace-memory
awake-isolated-learning-shared-dream-no-trace-memory
awake-exchange-no-learning-shared-dream-no-trace-memory
awake-exchange-learning-shared-dream-no-trace-memory
dream-isolated-no-learning-shared-dream-no-trace-memory
dream-isolated-learning-shared-dream-no-trace-memory
dream-exchange-no-learning-shared-dream-no-trace-memory
dream-exchange-learning-shared-dream-no-trace-memory
```

The clean comparison is awake and isolated: `awake-isolated-no-learning-no-trace-memory` (no traces, no learning), `awake-isolated-no-learning` (traces stored but not retrieved), and `awake-isolated-learning` (trace recall and learning enabled). “Learning” remains a composite toggle for immediate reward Q updates, recall bias, and replay/shared-scene policy updates. In the trace-storage-off learning-on condition, immediate reward Q updates remain active. See the [experimental design](docs/experimental-design.md) for dependencies and interpretation limits.

## Model and scientific scope

The world is a toroidal grid with food, fixed hazards, and deterministic regrowth. Organisms choose among five actions: stay or move one tile north, east, south, or west. Basal metabolism, food, and hazards change energy; movement carries a decision-score penalty. Reproduction uses a fixed interval, bounded mutation, and a population cap. The [mathematical model](docs/mathematical-model.md) specifies the update rules.

When trace storage is enabled, organisms encode bounded event memories. The trace-storage-off arms retain none. The learning factor controls immediate reward-driven action-value updates and, when traces are available, recall bias and trace-derived policy updates. It does not separate those learning operations. The dream factor enables periodic offline replay over stored traces. Threat traces use a programmed negative update; later outcomes are measured rather than assumed to show successful rehearsal. Waking exchange copies an eligible nearby trace while retaining source provenance.

Shared scenes are a separate operation. At a dream interval, nearby organisms with sociality of at least 0.25 can form groups of up to four within toroidal Manhattan distance six. The scene uses up to two recent traces per participant, capped by the configured dream-node budget. It records contributor and original-source IDs without inserting those traces into another organism’s waking memory. If learning is enabled, scene fragments update participants’ action values with fixed rules.

Food-linked flecks are deterministic renderer samples: their count depends on actual tile food. They do not represent extra food or simulated organisms. All visual views read simulation state; WGPU draws the view but does not update ecological state.

“Recurring symbols” count fixed cue/action codes that occur at least three times. This is an operational pattern counter, not an inference of meaning. Reports describe only the specified model, seed, and measured outcomes. They do not establish biological sleep, intelligence, or consciousness.

### Research milestones

| Milestone | Implemented scope |
| --- | --- |
| HYPNOS | Toroidal food/hazard ecology, energy economy, births, deaths, and regrowth. |
| MNEMOSYNE | Bounded cue-linked memories, salience decay, numeric reward proxies, and action values. |
| MORPHEUS | Deterministic memory replay with serializable nodes and source links. |
| PHOBETOR | Programmed rehearsal of threat-tagged events and optional policy updates. |
| PHANTASOS | Bounded shared scenes with participant and trace provenance, separate from waking memory exchange. |
| OUROBOROS | Hard recursion-depth, replay-node, group-size, session-count, and retained-history bounds. |
| MYTHOS | Transparent cue/action recurrence counts under an explicit threshold. |
| AWAKENING | Native WGPU-backed 2D/perspective views, selection, camera controls, live telemetry, checkpointing, and factorial comparison. |

The legacy 32-arm factorial command has a trace-storage-off control but does not itself implement held-out evaluation, yoked transfer, or compute-matched neutral replay. The separate [paired held-out study](docs/scientific-method.md) compares nested and flat dreaming with matched work, neutral and frozen controls, and seed-level uncertainty. The [Yoked Chorus study](docs/yoked-chorus.md) evaluates shared, partitioned, and direct-transfer conditions. Neither exploratory study established a benefit for its corresponding intervention; see the protocols for the tested conditions and limits.

## Architecture

```mermaid
flowchart LR
  Model[Versioned model types] --> Sim[Deterministic simulation]
  RNG[Keyed SplitMix64 streams] --> Sim
  World[World physics and resources] --> Sim
  Memory[Associative memory] --> Sim
  Dream[Bounded replay] --> Sim
  Shared[Bounded shared scenes] --> Sim
  Sim --> Snapshot[Telemetry and provenance records]
  Snapshot --> UI[Native eframe observatory]
  UI --> GPU[WGPU raster backend]
  Snapshot --> Archive[Versioned JSON checkpoint/archive]
  Archive --> CLI[Headless factorial CLI]
  CLI --> SVG[Observed-data SVG plot]
```

The core stores entities in stable vectors and evaluates policies in parallel with Rayon. Each random stream is keyed by `(master seed, tick, organism ID, semantic channel)`, not by worker scheduling. State updates and telemetry use stable order. Cross-platform floating-point bit identity is not promised.

The observatory and batch engine share one `Simulation` state. Rendering is read-only with respect to the ecology. The perspective mode is a projection rasterized through eframe’s WGPU backend, not a GPU physics engine or a full 3D mesh scene.

![ONEIRIC architecture diagram](assets/architecture.png)

See [architecture notes](docs/architecture.md) and [experimental design](docs/experimental-design.md) for module responsibilities, bounds, controls, and limitations.

## Build, test, and benchmark

```bash
cargo fmt --all -- --check
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo bench --bench reproducibility --locked
```

The benchmark uses fixed seeds and prints state fingerprints separately from measured runtime. Tests cover deterministic random streams, resource and memory bounds, replay and shared-scene provenance, all 32 paired treatment combinations, no-trace invariants, seeded outcomes, and checkpoint round trips.

Checkpoint loading requires a matching model version. No automatic migration from earlier model versions is provided.

GitHub Actions verifies Linux and Windows builds. The Ridge Observatory release additionally verifies native startup from the extracted x64 packages, replay parity, and SHA-256 checksums before publication. The historical [v0.3.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.3.0) was published by successful [native release run 49108349673](https://github.com/ShamelesAbyss/oneiric/actions/runs/49108349673):

- [Linux x64 tarball](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-linux-x64.tar.gz) · [SHA-256 sidecar](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-linux-x64.tar.gz.sha256) · `6960673016ff9db6f5ccfa2440efd62f587fea744aa453122eeaa8f3af45e716`
- [Windows x64 ZIP](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-windows-x64.zip) · [SHA-256 sidecar](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-windows-x64.zip.sha256) · `e16dec147e63271eab9b19e19d8613d3ceb73d82f451b370d9a8782559fd4e1f`

Both v0.3.0 downloads passed sidecar verification. The Linux archive contains an x86-64 ELF executable; the Windows archive contains an x86-64 PE32+ executable. The earlier [v0.2.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.2.0) remains available:

- Linux x64 tarball: [download](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-linux-x64.tar.gz) · [SHA-256 sidecar](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-linux-x64.tar.gz.sha256) · `0caee4915e2b40eb5bebadd268b22df2696d90bc1962f297bc9db66519e7fac4`
- Windows x64 ZIP: [download](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-windows-x64.zip) · [SHA-256 sidecar](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-windows-x64.zip.sha256) · `d4ce94e312b44712869a979ee44141f4a5c5200fda90cc5de8577e60ac394068`

The initial [v0.1.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.1.0) remains available. The v0.3.0 source at [`d759f05`](https://github.com/ShamelesAbyss/oneiric/commit/d759f05) adds trace-storage controls; [CI run 49104880731](https://github.com/ShamelesAbyss/oneiric/actions/runs/49104880731) passed on Ubuntu and Windows. Follow-up [CI run 49106848419](https://github.com/ShamelesAbyss/oneiric/actions/runs/49106848419) passed for the release-target commit `3457213`.

## Project files

- `src/model.rs`, `world.rs`, `memory.rs`, `dream.rs`, `shared_dream.rs`, and `sim.rs`: independently testable model subsystems.
- `src/experiment.rs`: 32-condition matched-seed runner and outcome measures.
- `src/persistence.rs`: schema-checked checkpoints and archives.
- `src/observatory.rs` and `src/gui.rs`: state-linked visualization and native WGPU observatory.
- `src/main.rs`: desktop default and headless `run`, `init`, and `resume` commands.
- `benches/reproducibility.rs`: fixed-seed benchmark and state fingerprints.
- `docs/`: mathematical model, architecture, and research protocol.
- `docs/brand/`: original identity guide, banner, and orbital emblem.
- `HANDOFF.md`: checkpoint status and next-agent instructions.

## License

MIT. See [LICENSE](LICENSE).

### In Loving Memory of Ashlan Haley Rapponotti

*June 21, 2003 – November 13, 2026*

For the beautiful woman who listened to my passions, believed in me, and made my world a happier place simply by being part of it.

Every creation, every discovery, and every milestone reached carries a piece of my heart dedicated to you.

**Forever loved. Forever missed. Forever remembered.** 💜

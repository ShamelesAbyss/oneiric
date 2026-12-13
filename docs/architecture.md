# Architecture

## Runtime components

ONEIRIC is a Rust application with a deterministic simulation core and a native visualization shell. The process starts with the WGPU-backed desktop observatory when no command is supplied. Batch experiments run through the same simulation library without creating a window.

| Module | Responsibility | Deterministic state? |
| --- | --- | --- |
| `model.rs` | Versioned organisms, genomes, cues, memories, dream nodes, lineages, controls, configuration, and telemetry. | Yes; serialized. |
| `rng.rs` | SplitMix64 generator and semantic-coordinate seed derivation. | Yes. |
| `world.rs` | Toroidal resource and hazard layers, including keyed regrowth. | Yes; serialized. |
| `memory.rs` | Event encoding, cue-matched recall, salience decay, and provenance-preserving transfer. | Yes. |
| `dream.rs` | Memory-fragment replay with parent links, depth limit, and node budget. | Yes. |
| `sim.rs` | Ordered tick phases, parallel policy evaluation, energy transitions, ecology, exchange, reproduction, and telemetry. | Yes. |
| `experiment.rs` | Matched-seed factorial arms, aggregate outcomes, and full terminal states. | Outcome fields and final state are deterministic; measured time is not. |
| `persistence.rs` | Atomic JSON checkpoint/archive writes and version checks. | Yes; durable. |
| `observatory.rs` | Renderer-neutral budgets and SVG population history. | Yes, given archived data. |
| `gui.rs` | eframe controls and native WGPU-backed observation views. | Rendering is read-only with respect to the engine. |

## Tick order

A simulation tick proceeds in this order:

1. Each living organism selects one of five cardinal actions using the same immutable world snapshot. Rayon returns results in indexed input order.
2. The engine applies moves, food consumption, hazard events, energy costs, event-memory encoding, and waking policy updates in population order.
3. Organisms that reach zero energy or the age limit are removed and receive a death timestamp in the lineage table.
4. At configured intervals, eligible organisms replay stored traces. A trace is appended to the persistent dream-node history.
5. At configured intervals, each receiver considers nearby donors. Ties sort by distance and stable organism ID; transferred memories retain their source ID.
6. Every thirtieth tick, eligible parents may reproduce. Child IDs increase monotonically, parent IDs are stored, and genome mutation uses a keyed random stream.
7. Food regrows from a cell-keyed stream, then telemetry is recorded.

The population cap is four times the initial cohort. Dream histories are trimmed to the newest 100,000 nodes per simulation. Memory capacity is configured per organism. These are explicit implementation bounds, not adaptive claims about resource requirements.

## Randomness and parallelism

The generator is SplitMix64 (`oneiric-splitmix64-v1`). A draw stream is derived from the master seed, tick, stable entity ID, and a semantic channel. For example, movement noise and hazard exposure use different channels. Parallel task scheduling therefore cannot redirect one agent’s random draws to another agent.

Policy evaluation reads the same world snapshot and returns one decision per organism. Mutations to shared resource tiles happen only afterward, in stable population order. The model avoids consequential unordered-map iteration; recurring symbol counts use an ordered map. Exact bitwise reproducibility is scoped to the same code and compatible Rust floating-point runtime. The project does not promise equivalence across CPU architectures or compiler versions.

## WGPU observatory

eframe selects its WGPU renderer for the native application. The interface submits the current immutable simulation view as batched shapes. Food color represents the tile quantity, hazard marks represent the tile hazard layer, and each organism marker uses its actual coordinates and energy. The energy-derived vertical offset in orbit mode is a visualization mapping.

The 2D and perspective modes use one shared state snapshot. Perspective camera yaw approaches its target smoothly; mouse drag changes orbit and wheel input adjusts zoom. The draw-instance slider limits the number of environment and organism primitives. The GUI tracks frame duration and calculates an approximate frame rate from recent redraw intervals. This is a measured diagnostic; display synchronization, GPU capability, window size, and driver scheduling affect the result.

The renderer does not step the ecology on the GPU. The CPU simulation is authoritative, and the WGPU device never writes world state. Most CI tests do not require an adapter or display; native packaging only verifies compilation. Interactive startup still requires a usable desktop session and a working WGPU backend.

## Persistence

A checkpoint envelope includes a schema version and model/RNG version tags. The simulation body contains configuration, treatment, tick counter, world layers, living population, genome and action values, bounded memories, cumulative statistics, dream-node traces, lineage records, and telemetry. Writes go to a temporary sibling and are renamed after serialization and flush.

Experiment archives contain metadata plus each replicate’s treatment, outcome, full telemetry, and ending checkpoint state. They are JSON to keep runs inspectable and portable. They can become large as the run length, population, and replay depth grow.

## Platform boundaries

The core modules do not need a display, GPU, native window, or AI API. The GUI uses the WGPU renderer and is built for Linux and Windows by the workflow. GPU drivers and system libraries remain host responsibilities. GitHub Actions performs compilation and CPU tests; it does not claim that a physical GPU was available or visually validate a desktop on the runner.

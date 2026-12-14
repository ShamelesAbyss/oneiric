# Living Dreamscape engineering audit

Source baseline: `79f400e` (v0.5.0). Host: Windows, Intel Core i9-14900HX,
NVIDIA GeForce RTX 4070 Laptop GPU (driver 32.0.16.1742). No claim is made
about desktop RTX 4070 performance or physical presentation rate.

## Repository review

The source consists of 26 Rust modules, one WGSL habitat pass, Python packaging
and native capture tools, four hosted workflows, and preserved scientific archives.
The authoritative engine is `sim.rs`; tick phases mutate in stable population order.
`rng.rs` derives independent semantic streams. `model.rs` stores genomes,
memories, lineage and telemetry. `world.rs` contains toroidal resource/hazard
layers and keyed regrowth. `memory.rs` encodes bounded provenance-bearing traces,
retrieves cue matches and decays salience. `dream.rs` performs bounded associative
replay. `counterfactual.rs` executes independent synthetic alternatives from
observed anchors. `collective.rs` accounts for simultaneous integer resource
allocation; `nested.rs` has explicit decision/depth budgets and parent links.

`shared_dream.rs` constructs stable local rosters; `study.rs`, `chorus.rs`,
`chorus_sensitivity.rs`, and `chorus_ridge.rs` preserve seed-level controls and
held-out protocols. The observatory/ledger modules export those audited results.
`ridge_desk.rs` uses a dedicated worker and one Rayon thread for archive replay.
`persistence.rs` bounds input/output bytes, validates model/schema/RNG tags and
atomically persists checkpoints. No migration, archive rewriting or scientific
model extension is part of this visual milestone.

`gui_worker.rs` sends one command/reply at a time through bounded channels.
Snapshots copy the world, population summaries, retained telemetry and lineage;
only the focused organism receives its full memories and recent dream records.
`gui.rs` owns view/camera state. `aetherium.rs` uploads a bounded food/hazard texture
only when its revision changes; a fullscreen WGSL triangle samples the field.
Camera-only redraws update a 48-byte uniform. The baseline organism layer submits
several translucent circles per visible specimen through egui; it has no body
geometry, interpolation or view-dependent phenotype.

Linux/Windows CI checks formatting, tests, Clippy, native release builds, exact
Chorus/Ridge archive hashes, ledger exports and a real Linux evidence-desk capture.
Candidate tooling validates extracted executables, checkpoint resume, startup,
SHA-256 sidecars and manifests. The old tag workflow does not gate publication on
the full research suite; a future stable release must use qualification gates.
Historical version-specific workflows and releases must not be repurposed.

## Findings and decisions

| Area | Evidence | Action / boundary |
| --- | --- | --- |
| CPU dispatch | 64-founder single-worker runs outperform four-worker runs | Evaluate small cohorts sequentially; preserve indexed policy results |
| Donor selection | Every receiver allocates/sorts all nearby donors, then takes first | Use lexicographic minimum with identical distance/ID/index ordering |
| Snapshot allocation | World and retained instrument history copied on every reply | Bounded already; measure separately before changing communication semantics |
| GPU field | Revision caching avoids uploads while paused | Preserve cache; layer selection uses uniforms |
| Organism cost | Layered glow circles and fixed quality-dependent population cap | Batch color geometry; reduce body detail rather than hide individuals |
| Synchronization | Paint thread is detached, but snapshots directly set cell positions | Read-only stable-ID interpolation, shortest toroidal displacement |
| Scaling | Fixed 305-point rail has no outer scroll; forced scale factor 1 | Scroll controls; respect native DPI |
| Empty state | Chart returns before explanation when fewer than two points exist | Explicit tick-zero guidance; never auto-start |
| Timing | UI update timer excludes GPU, presentation and simulation worker | Label update frequency honestly; no FPS claim |
| Memory network | Actual cue/symbol links; pulses decorative | Keep bounds; expose age, salience, original provenance |
| Scientific gaps | No historical food-availability/memory/genome/birth/death series in TelemetryPoint; no ancestral genome in LineageRecord | Do not fabricate data or silently change schema; display available counters and current traits |
| Experiments | 32-arm experiment shares global Rayon pool | Retain detached execution; do not claim contention eliminated |

## Pre-change measurement

`cargo bench --locked --bench reproducibility` completed in optimized mode.
Compilation is excluded. Four seeds, 64 founders, 1,000 ticks:

| Seed | elapsed ms | population fingerprint |
| ---: | ---: | --- |
| 44041 | 794.120 | b17580c2f097b8bd |
| 44042 | 896.787 | 46bc0eaf790fee74 |
| 44043 | 798.689 | ca0501b6cbcd9c7b |
| 44044 | 878.514 | 4ccb2d5d68df3ab7 |

The scaling harness times stepping only, excluding initialization and full-state
serialization. Three seeds per size; 1,000 ticks, default waking/dream/exchange
configuration. Full serialized-state hashes matched across worker counts.
These are single runs per seed, not confidence intervals.

| Founders | 1 worker elapsed ms range | 4 workers elapsed ms range |
| ---: | ---: | ---: |
| 64 | 183.768–218.594 | 231.495–286.000 |
| 256 | 852.899–969.893 | 823.351–917.848 |
| 512 | 1457.022–1525.787 | 1202.080–1339.842 |

A real native v0.5.0 window was observed and captured at tick zero. The owner’s
referenced screenshot was absent from the supplied attachment; the captured
unmodified release-source build is the available visual baseline. GPU timestamps,
physical presentation FPS, high/low native 1080p/1440p timings and process resource
samples require separate measurements and are not implied by these CPU results.

## RUN side-display instability

Owner report: the side display skips and jumps while RUN is active. Source tracing
found an exact per-tick layout discontinuity: `poll_worker` sets `field = None`
when a new snapshot arrives; `left_controls` used `if let Some(field)` to emit the
field-packet label; only later in that update does `draw_aetherium` rebuild it.
The label therefore vanished for one update on every tick. All later controls
shifted up and then back down, independently of simulation or GPU throughput.

The packet row now remains allocated and uses the last measured packet size.
Live counters use fixed 18-point rows with clipped label/value columns and
monospaced right-aligned values. RUN and PAUSE share a fixed button width. The
outer rail has a stable non-shrinking scroll area. A headless egui regression test
renders the actual rail and compares instrument y coordinates with the cache
present, invalidated, and rebuilt while tick/counter digit counts increase.

## Native functional qualification and local checks

The optimized Windows v0.6.0 executable launched on the RTX 4070 Laptop adapter
through Vulkan. All 24 combinations of 64/256/512 founders, 1920x1080/2560x1440
physical content sizes, Low/High detail and paused/active state produced reports.
Every requested size matched the measured physical size; every paused case
remained at tick zero and every active case advanced. See
`performance/native-functional-matrix.csv`. Runs were three-second launches;
they establish functional coverage, not steady-state performance or presentation
FPS. One preliminary sweep overlapped a short Clippy check, so no comparative
native timing claim is derived from it. A later timing sweep was stopped at the
owner's request; it is not presented as a completed benchmark.

Local `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`,
`cargo test --locked` (59 tests), and `cargo build --release --locked` passed.
The tests include actual egui rail geometry through RUN cache invalidation,
toroidal interpolation/pause/reset, Rayon state equality, checkpoint continuation,
scientific controls and research archive validation. Hosted Linux/Windows replay,
build and extracted-package qualification are required by the stable workflow.

The captured native before view is unmodified v0.5.0 at tick zero. The after view
is v0.6.0 during RUN at tick 16; this is a visual comparison, not a matched
scientific state comparison. Both are preserved in `docs/screenshots/`.
The owner confirmed improved layout/appearance and requested stable publication,
then a pause. Do not continue the campaign or launch local windows after release
without a new owner request.

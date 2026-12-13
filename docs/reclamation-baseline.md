# Reclamation: the v0.3.0 reference

This is a frozen reference for Operation Lucid Ascension, not a result from a
corrected model. The public v0.3.0 tag resolves to
`34572131ed91b406f0c5adba9e7d5fc02c6e25a5`; work started from public main
`43df146e81c8f4e171aef7822d2e2dccd5f57d12`. The historical tag, packages,
MIT license, and artwork are not being rewritten.

## What was verified

The public release was stable. Both archive downloads and their sidecars matched
the GitHub asset digests and each other. The Linux archive contains an x86-64
ELF, used below; the Windows archive contains an x86-64 PE executable. PE
inspection is not a Windows launch test. The released Linux WGPU observatory also opened a native
1600×1020 window under Xvfb with Mesa lavapipe. A captured frame showed the
interactive observatory; this is a software-rendered startup smoke test, not
a physical-GPU performance measurement.

| Public v0.3.0 archive | SHA-256 |
| --- | --- |
| Linux x64 | `6960673016ff9db6f5ccfa2440efd62f587fea744aa453122eeaa8f3af45e716` |
| Windows x64 | `e16dec147e63271eab9b19e19d8613d3ceb73d82f451b370d9a8782559fd4e1f` |

### Reproduce the fixed workload

Run the **released Linux v0.3.0 binary**, not a later model, twice from a fresh
directory:

```sh
RAYON_NUM_THREADS=4 ./oneiric run --seed 44041 --ticks 200 --population 32 --replicates 2 --output four.json --svg four.svg
RAYON_NUM_THREADS=1 ./oneiric run --seed 44041 --ticks 200 --population 32 --replicates 2 --output one.json --svg one.svg
```

Both runs used 48×48 worlds and evaluated all 32 arms per replicate. Seeds were
44,041 and 11,400,714,819,323,242,526. All 64 semantic arm records agreed
between the one- and four-worker runs: remove only each
`replicates[*].arms[*].outcome.runtime_micros` before comparing decoded JSON.
That comparison includes all recorded telemetry and serialized final states.
The generated SVGs were also byte-identical. Sorting JSON keys and using
Python's compact separators `(",", ":")` gives a semantic archive SHA-256 of
`38a9573d1c53f8fa069768c5bb4080a9d3ec1f513e873daa91bcbab0fff6dda7`.
Final population was 39–43. This is limited to the stated workload and build,
not evidence that dreaming improved survival.

| Released Linux executable, one cloud sample | Min | Median | Max |
| --- | ---: | ---: | ---: |
| 1 Rayon worker, arm wall time | 6.54 ms | 8.07 ms | 14.03 ms |
| 4 Rayon workers, arm wall time | 7.87 ms | 23.68 ms | 52.56 ms |

These are arm wall times from two sequential fixed-workload runs on a shared
Linux host, excluding archive writing. They are descriptive, not a scaling
claim. The full pretty JSON for the four-worker run occupied approximately
48 MiB. The existing benchmark fingerprint covers only individual IDs,
positions and energy, so it cannot establish full replay equivalence by itself.
The complete semantic comparison above is stronger for this fixture.

## Source audit

| Boundary | Observation and implication |
| --- | --- |
| World and RNG | Toroidal dimensions, keyed SplitMix64 streams and serialized world updates make the small fixed run replayable. Stable serial consumption still gives vector order priority when organisms contest a tile. |
| Energy and reproduction | A `-0.10` basal term currently changes reward but not energy, contradicting the documented waking equations. The offspring learning-rate multiplier repeatedly shrinks the entire inherited value rather than just mutational noise. Both distort ecological comparisons. |
| Trace replay and exchange | Bounded local traces retain source IDs. Replay follows one successor at a time and can bounce between two traces because it checks only the immediately previous index. Waking exchange uses a deterministic donor snapshot. No trajectory runs in a secondary world. |
| Shared dreaming | Disjoint nearby groups pool recorded traces and apply programmed Q adjustments. Participants do not choose actions or affect a shared environment inside a session. |
| Design and reporting | Thirty-two nominal arms contain inert combinations. One learning flag couples immediate reward updates, recall, and trace-derived updates. The field labeled behavioral diversity bins four genome values rather than measuring behavior. An already-empty population advances time without recording telemetry or regrowing food. |
| Persistence | Versioned JSON and validation are useful foundations. Checkpoint/archive writing shares a fixed temp suffix, JSON loads have no size preflight, and batch archives duplicate telemetry. Genealogy and telemetry accumulate without caps. Independent scalar tick, replicate, and world limits do not bound aggregate work. |
| Native observatory | eframe uses WGPU and reads real simulation data. Matched batch comparisons use a worker thread, but manual and automatic simulation ticks still run inside UI callbacks. A cap on ticks per frame is not a wall-time limit. |
| Third-party stack | The locked application stack is Rust: eframe/WGPU, rayon, clap, serde/serde_json, anyhow; tempfile is test-only. WGPU is a renderer, not an ecological accelerator. No LLM or network model is required. |

## Readiness sequence

1. **Equilibrium:** test basal loss in food-free/no-hazard cells; test inheritance
   drift and bounds, post-extinction traces, acyclic replay, and explicit
   treatment activation. Label genomic descriptors correctly. Make archive and
   simulation budgets meaningful and move expensive ticks off the paint path.
   Version changed model semantics; old checkpoints must not silently continue
   under new rules.
2. **Morpheus / Phantasos / Ouroboros:** require stateful executable synthetic
   worlds, separate provenance, and instrumented budgets before calling a replay
   a counterfactual, shared, or nested environment.
3. **Aetherium / Scientific Method / Awakening:** only render recorded state,
   compare matched-work controls on held-out seeds, retain null results, and
   verify exact native packages before a release.

The original orbital graphic and banner remain the source artwork. No image
is presented here as a runtime capture.

### Resource envelope (Equilibrium preview)

The model identifier for this checkpoint is `oneiric-model-equilibrium-2`;
factorial archives use schema 4. The public v0.3.0 builds remain available to
open their own checkpoints. No checkpoint written under different rules is
silently migrated.

A world starts with at most 512 founders (four times that many living
organisms), dimensions at most 512 × 512, and a cumulative maximum of 10 million
ticks. Factorial jobs additionally check their **whole** campaign before
allocating. The deterministic proxy accounts for all 32 arms and all replicates,
including the memory scans, pairwise exchanges, replay and shared scenes enabled
in each arm. The limits are 8 billion weighted work units and a conservative
512 MiB retained-state estimate. These are admission controls, not a prediction
of wall-clock time or process RSS. Use smaller batches or fewer ticks for a
rejected configuration. Pretty-printed archives have a separate enforced
512 MiB disk limit; checkpoints are capped at 128 MiB on both read and write.

Population charts use ticks, not sample indices. When the population history
grows past roughly 2,048 observations, a power-of-two sample period retains the
founding point, the exact first extinction observation (if any), and the most
recent tick. Peaks between retained points are not interpolated as facts. The
genealogy keeps living records and recent dead ones, retiring old dead records in
batches above 16,384 entries. The archive reports the omitted count; a displayed
organism may have a parent whose record has aged out. Solo replay keeps up to
100,000 recent nodes and shared replay up to 20,000 recent sessions without
moving the whole log when older entries drop off.

A bounded write uses an exclusive temporary file in the destination directory,
flushes and synchronizes it, then replaces the requested output path. On Unix,
the parent directory is synchronized as well. A failed serialization or size
check does not overwrite a previous checkpoint.

### Live instrumentation and observed action distributions

The next checkpoint, `oneiric-model-equilibrium-3` (archive schema 5), keeps
the same bounded envelope. The native window now schedules a maximum of one
background command at a time: step batches, save, load, reset, and focus
inspection. It paints an owned display snapshot rather than waiting on a lock
or advancing the simulation. The snapshot includes only the focused specimen's
episode and replay detail. Save still serializes the full, worker-owned state.
The seed control applies on reset so it cannot accidentally alter the RNG of an
in-progress specimen or make its checkpoint inconsistent with its habitat.

Each living organism records a five-bin histogram of actual waking actions for
its lifetime. The archive reports the number of observed survivors and
`[H(mean p_i) − mean H(p_i)] / log(5)` across their empirical action
distributions, giving each eligible survivor equal weight. Fewer than two
survivors with actions produces `null`, not zero. This is action-distribution
divergence among survivors; it is not a general behavioral diversity score, a
measurement of dead organisms, or evidence that a treatment improves behavior.
The genetic trait count is separately labeled `genome_trait_bins`.

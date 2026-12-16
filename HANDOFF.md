# ONEIRIC handoff

Updated: 2026-12-15

## Current owner authorization

Operation Noctilucent supersedes the completed Living Dreamscape pause. Work only
inside ONEIRIC. Keep local observatory/profiling windows closed; use headless runs
and hosted native captures. Honor five minutes between build/check operations and
CI-triggering pushes. Preserve the exact final README memorial dedication.

## Baseline and compatibility

Stable baseline: v0.6.0 / 519d98f205180aadc23b0e2d917de2552adfecca.
Legacy model: oneiric-model-ouroboros-1; RNG: oneiric-splitmix64-v1. Existing archives,
releases and model identifiers remain unchanged. The default native launch and all
legacy CLI commands remain legacy. No implicit checkpoint migration is authorized.

## Current implementation (foundation slice)

- `hippocampus.rs`: bounded working references, episodic observations, rolling
  pattern support with exact original records, temporal/spatial graph associations,
  one-hop context retrieval, explicit Personal/Social origins, separate inferred
  and synthetic evidence types that waking retrieval never reads.
- `noctilucent.rs`: separately versioned experimental Lab wrapping the unchanged
  serialized legacy core. Independently selectable memory and controller modes;
  compact eight-input action-conditioned residual controller with bounded learning.
  Newborn controllers initialize from a separate keyed stream, never copied learning.
- `sim.rs`: an optional read-only policy residual hook; the None path preserves
  legacy order and RNG draws. The legacy-control test compares full serialized state.
- Separate strict cognitive checkpoint envelope, atomic bounded writes, explicit
  same-model loading, complete controller/memory/history continuation.
- Native worker snapshots copy only the selected cognitive state. Inner Sanctum
  shows recorded inputs, pre-update predictions, current weights, actual reward,
  observation graph and pattern support. No invented neural activation.
- Headless cognitive run/resume/inspect/study/audit commands and comparative CPU
  benchmark. No local native windows have been launched for this campaign.
- The RUN layout regression remains in place.

## Scientific validation

Protocol was written before results: `docs/research/noctilucent-protocol.md`.
The registered study uses yoked acquisition, six independently configured arms,
fixed frozen-parameter held-out probes, raw founder/case outcomes, independent seed
blocks, and pointwise bootstrap intervals. It tests limited transfer, not survival,
adaptive dreaming, consciousness or general intelligence.

The v0.6.0 headless scaling baseline completed for 64/256/512 founders and one/four
workers with matching full-state hashes. Raw local baseline is in the parent work
folder until archived into docs/performance.

The initial test pass found a cognitive floating-point checkpoint continuation
failure (64 passed, one failed). Enabling JSON float_roundtrip parsing corrected it.
The next full locked suite passed all 65 tests, including exact cognitive resume,
legacy state parity, cross-worker equality, archive audits, memory bounds, worker
inspection and the RUN sidebar layout regression. New study results and optimized
cognitive performance measurements are still pending. Baseline fingerprints are now
asserted by the legacy scaling benchmark.

## Outstanding milestones and release gate

Adaptive sleep/wake, branching world models, adaptive recursive search, trust and
signaling, cognitive genetics, ancestral cognitive records, and a complete historical
event timeline are not implemented. Existing legacy dream engines remain available
only in the legacy mode; no adaptive-dream finding has been established.

Next: run strict lint and legacy hashes/archive replay; run the registered study without tuning; record negative/uncertain results;
benchmark all three population sizes. Complete hosted Windows/Linux native capture
and package qualification before considering v0.7.0 | Noctilucent. Publish only a
coherent qualified foundation release and explicitly report the incomplete scope.
Historical methodology and previous release evidence remain in docs/ and README.

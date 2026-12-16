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

The v0.6.0 scaling baseline completed for 64/256/512 founders and one/four
workers with identical full-state hashes. The legacy scaling benchmark now asserts
all 18 recorded fingerprints in docs/performance/noctilucent-v060-baseline.csv.

Local locked suite: 65 tests passed, including exact cognitive continuation,
legacy byte parity, cross-worker equality, archived protocols and RUN layout.
A previous floating-point JSON continuation failure was corrected with exact
float_roundtrip parsing. Strict Clippy passed. The source is formatted; hosted CI
and stable qualification must check the exact release commit, not infer success
from earlier local runs.

The full registered study ran and audited exactly. All five intervals include
zero; there is no demonstrated transfer benefit in this setting. Canonical archive:
fa92be41c03c7fbe07467241eaf6cab4f18cf5ac0ac087a9dbf7b8d045d70e53.
See docs/research/noctilucent-results.md and the complete raw founder/case archive.
Do not tune this protocol after these outcomes or replace its evidence silently.

Retrieval optimization preserved all twelve complete benchmark state fingerprints
and the full study archive. Four-worker cognitive stepping fell from 134.987 /
609.722 / 1604.008 ms to 90.759 / 414.003 / 1242.311 ms per 100 ticks at 64/256/512
founders. It remains substantially costlier than the legacy wrapper. Sampled process
RSS and end-to-end CLI time are reported separately; see docs/performance/noctilucent.md.
No physical GPU, presentation cadence or local native GUI performance is claimed.

## Release boundary

Target v0.7.0 | Noctilucent is this HIPPOCAMPUS/PROMETHEUS foundation slice, not the
entire campaign. The default application and old CLI are legacy; experimental runs
require explicit creation/loading. Cognitive checkpoints have a separate 512 MiB
byte cap, strict mode validation and no implicit migration. All existing archives
and published releases remain immutable.

Stable publication is gated by the qualified release workflow: Windows/Linux
format, strict lint, complete tests, old archive hashes, canonical cognitive study,
extracted native startup, both checkpoint/study parities, hosted inspector capture,
and independently redownloaded checksums. The release manifest and actual hosted
run are authoritative for the exact qualified source and assets.

## Outstanding milestones and release gate

Adaptive sleep/wake, branching world models, adaptive recursive search, trust and
signaling, cognitive genetics, ancestral cognitive records, and a complete historical
event timeline are not implemented. Existing legacy dream engines remain available
only in the legacy mode; no adaptive-dream finding has been established.

Next actionable research milestone: register HYPNAGOGIA before implementation,
with distinct costed computational rest states, fixed/adaptive/no-dream controls,
matched offline budgets and exact continuation. A persistent-location or partial-
observation transfer task may be separately registered to test the memory hypothesis;
the current fresh-map null result must remain intact. Extend the experimental model
identifier for changed scientific semantics and preserve v0.7.0 reproduction.

# Noctilucent performance measurement scope

Host: Windows x64, Intel Core i9-14900HX. The legacy v0.6.0 baseline and new cognitive
runs use headless Rust execution; local native observation windows remain closed.
GPU execution, physical presentation cadence and native UI preparation are not
measured here. Hosted software-rendered captures are functional evidence only.

`benches/cognition.rs` compares the legacy-control wrapper and hierarchical/contextual
wrapper at seed 44041, 64/256/512 founders, 100 steps and one/four Rayon workers.
Both use the same awake, isolated, learning treatment. Initialization, validation
and JSON serialization are excluded from the step wall timer. These are individual
runs, not latency distributions or a claim about all ecological configurations.
The mode can affect later population, so the raw output records final population.
Serialized state size includes the underlying trace ledger, extra graph/source
copies, parameters and recent history; it is not resident memory.

The legacy 1,000-step benchmark has a different dream/exchange configuration and
must not be used as a direct timing comparator for these 100-step waking runs.
It is retained as a full-state reproducibility control, with all 18 baseline hashes
asserted against v0.6.0.

The first cognitive implementation measured 1.574–1.604 seconds per 100 steps at
512 founders versus 0.249–0.276 seconds for the legacy wrapper. State sizes were
12,113,566 versus 5,265,516 serialized bytes. Retrieval was found to construct and
scan graph sets even for queries with no matching location. Moving deduplication
after spatial filtering and returning early for no match preserves record ordering
and arithmetic on matching records. Before/after fingerprint equality and full
study regeneration are required to qualify this optimization.

`tools/profile_cognition.py` launches only headless CLI runs with Windows
CREATE_NO_WINDOW. Its wall time includes checkpoint I/O; sampled process working
set and CPU time are separate from the Rust stepping timer. Sampling can miss peaks
or final CPU increments and is labeled accordingly. These values cannot be read as
GPU time, total-system consumption or a steady-state frame-rate guarantee.

## Optimized retrieval and validation

All twelve complete state hashes and serialized sizes matched before/after the
retrieval optimization. The full registered twelve-block study also regenerated
byte-for-byte (archive SHA-256 fa92be41c03c7fbe07467241eaf6cab4f18cf5ac0ac087a9dbf7b8d045d70e53).

| Founders | 4-worker legacy wrapper, ms / 100 steps | Cognitive before, ms | Cognitive after, ms | Cognitive serialized bytes |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 18.416 | 134.987 | 90.759 | 1,302,367 |
| 256 | 98.372 | 609.722 | 414.003 | 5,224,411 |
| 512 | 253.114 | 1,604.008 | 1,242.311 | 12,113,566 |

The cognitive mode remains substantially more expensive. The reported reductions
(32.8%, 32.1%, 22.5%) compare individual before/after runs, not estimated population
means or a guarantee. Local neighbor counting and live-state retirement still
contain population scans; spatial indexing is a future measured optimization.

Raw files: `noctilucent-before-retrieval.csv`, `noctilucent-optimized.csv`, and
`noctilucent-resources.csv`. Resource rows are separate CLI process launches with
the environment-default Rayon pool, the same seed and 100 steps, including startup,
validation and checkpoint writing. They must not be directly substituted for the
one/four-worker stepping timer. Sampled working set and CPU time may miss peaks or
last increments. Both architecture rows use consistent settings within that matrix.

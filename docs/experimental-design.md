# Experimental design

## Question and scope

ONEIRIC asks whether specified memory operations change measurable behavior in a small artificial ecology. Its first experiment is a controlled software ablation. It does not model sleep physiology, establish animal-like cognition, or test for consciousness.

## Initial factorial design

Each replicate starts the eight populations from the same seed. Within one replicate, the world, initial positions, and starting genomes match across conditions. Three factors are switched on or off independently:

| Factor | Off condition | On condition |
| --- | --- | --- |
| Dream replay | No offline replay phase; waking event records continue. | Bounded cue/symbol-linked replay at the configured interval. |
| Memory exchange | Agents retain their own stored traces. | One recent eligible nearby trace may transfer to each receiver per exchange phase. |
| Experiential learning | Event traces do not bias action selection and action values do not update. | Cue recall and bounded action-value updates influence policy. |

This is a `2 × 2 × 2` design. All arms use the same ecology, event encoding, group size, update timing, memory capacity, and compute configuration. Different seeds supply independent initializations across replicates. Wall-clock time varies with system load and is separated from ecological measures.

## Outcomes

The runner exports founder survival fraction, final population, food and threat counts per initial organism, energy among current survivors, survivor memory count, coarse genotype diversity, dream/replay node counts, recursive-node counts, memory transfers, recurring-code counts, a deterministic work proxy, and wall-clock timing. The SVG plot uses each arm’s recorded population history.

Founder survival is calculated from the initial cohort’s living members. Descendants contribute to final population but not founder survival. This avoids presenting population growth as founder survival. Survivor-only energy and memory summaries remain conditional on survival and should be read with survival fraction.

## Mechanisms and observability

The labels correspond to source code and saved fields. Dream replay produces a parent-linked trace node only when it actually executes. A transferred memory retains its donor source ID. Lineage entries persist after an organism dies. The observatory plots these records; it does not synthesize activity to fill gaps.

The cue/action code called a “symbol” is derived by a fixed numerical mapping. A recurring code is one observed at least three times during replay. The model counts recurrence; it does not infer semantic content. Threat rehearsal lowers the selected action-value estimate for the replayed threat action according to a fixed rule. Later survival outcomes can be measured, but the replay itself does not prove successful threat learning.

## Important limitations in this first build

The current treatment design does not contain a no-memory arm. Disabling learning prevents recall from affecting behavior while the event store remains available, so the dream/no-learning cells can still execute replay and produce replay counts. Memory exchange is not matched to a yoked information-transfer control and has no explicit donor energy cost. A shared replay budget applies per organism and sleep interval, but the current arms are not compute-matched by substituting neutral replay into control arms. The simulation does not separate training environments from held-out evaluation environments.

These constraints matter when interpreting differences. The first implementation is useful for debugging the mechanics, validating persistence, and collecting reproducible traces. It is not yet a persuasive causal test of dream-like mechanisms.

## Follow-up protocol

Before interpreting a performance difference as an effect of replay or exchange, add these controls and evaluations:

1. Compare no memory, encoded-but-unretrieved memory, and retrieved memory.
2. Give controls a compute-matched random replay schedule; preserve memory capacity and waking action count.
3. Add neutral-replay and threat-rehearsal arms, then evaluate on held-out hazard patterns.
4. Add a yoked-transfer group receiving the same number and distribution of traces without local donor selection.
5. Log per-agent decisions, avoidable hazard encounters, false avoidance, death times, transfer sources, and task-specific outcomes.
6. Use multiple independent seeds, report every seed and distributions, and predefine founder death and censoring rules.
7. Vary recursion depth and node budget independently while holding total replay work fixed in comparison arms.
8. Make scientific claims only about the named metrics, tested seeds, and coded model.

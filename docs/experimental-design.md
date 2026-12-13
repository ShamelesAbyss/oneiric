# Experimental design

## Question and scope

ONEIRIC tests whether specified memory operations change measurable behavior in a small artificial ecology. The current experiment is a controlled software ablation. It does not model sleep physiology or test for consciousness.

## Treatment conditions

Each replicate starts all 16 treatment arms from the same seed. The world, initial locations, and starting genomes therefore match within each replicate. Four binary toggles define the nominal factorial:

| Factor | Off condition | On condition |
| --- | --- | --- |
| Dream replay | No offline replay; waking event records continue. | Bounded cue- and symbol-linked replay runs at the configured interval. |
| Waking memory exchange | Organisms retain their own stored traces. | Each receiver may copy one recent eligible nearby trace per exchange phase. |
| Experiential learning | Recall does not influence actions and action values do not update. | Cue recall and bounded action-value updates influence policy. |
| Shared dreams | No shared scene composition. | Nearby social organisms build bounded scenes from stored memory fragments during dream intervals. |

This is a nominal `2 × 2 × 2 × 2` design with 16 treatment codes. Shared scenes require ordinary dreaming. Therefore, the shared-dream toggle is intentionally inert in the eight arms with dreaming disabled. Estimate shared-scene contrasts among arms with dreaming enabled. Do not interpret the full design as four independent main effects without modeling the dependency and interactions.

All arms use the same ecology, event encoding, population, update timing, memory capacity, and configured work bounds. Different seeds provide independent initializations across replicates. Runtime varies with system load and remains separate from ecological outcomes.

## Shared-scene operation

At a dream interval, eligible organisms have sociality of at least `0.25`. Anchors are processed in organism-ID order. Each anchor forms one group with up to three unassigned eligible organisms within toroidal Manhattan distance six. Groups contain two to four participants and do not overlap within one interval.

Each participant contributes up to two recent traces. Fragments are ranked by salience, then recency and stable IDs. A scene contains at most the configured dream-node budget and at least one fragment. The simulation caps scene count at `1,024` per interval and retained session history at `20,000`.

Scene records preserve participant IDs, fragment contributors, original source IDs, cues, actions, valence, salience, and symbols. Fragments stay in the scene record; they are not copied into waking memory. When experiential learning is enabled, each participant receives bounded fixed action-value updates from scene fragments. These operations are separate from local waking memory exchange.

## Outcomes and cost measures

The runner exports founder survival fraction, final population, food and threat counts per initial organism, energy among current survivors, survivor memory count, coarse genotype diversity, dream and recursion node counts, waking memory transfers, shared-session and participant counts, fragment counts, recurring-code counts, a deterministic work proxy, and wall-clock timing. The SVG plot uses each arm’s recorded population history.

Founder survival counts living members of the initial cohort. Descendants contribute to final population but not founder survival. Survivor-only energy and memory summaries are conditional on survival and should be read with founder survival.

The deterministic work proxy adds population-tick operations, replay nodes, transferred traces, and shared-scene fragments. It is not a count of machine instructions or energy use. Wall-clock time is host-dependent profiling information.

## Mechanism observability

Dream replay produces a parent-linked node only when replay executes. Waking transferred memories retain their original source IDs. Shared scenes retain participant and fragment provenance without modifying waking memory stores. Lineage entries persist after an organism dies. The observatory plots these stored records; it does not synthesize missing activity.

The cue/action code called a “symbol” is derived by a fixed numerical mapping. A recurring code is one observed at least three times during replay. The model counts recurrence but does not infer semantic content. Threat rehearsal follows a fixed policy update. Later outcomes can be measured, but the mechanism alone does not prove successful learning.

## Limitations and follow-up protocol

The current treatment design does not contain a no-memory arm. Disabling learning prevents recall from affecting behavior while event storage remains available. The dream/no-learning arms can still execute replay and produce replay counts. Shared dreams are not compute-matched to a neutral group-replay control. Waking memory exchange has no yoked-transfer control and no explicit donor energy cost. Evaluation uses the same world-generating process rather than a held-out environment. The study has no formal statistical inference layer.

Before interpreting a performance difference as a causal effect, extend the protocol to:

1. Compare no memory, encoded-but-unretrieved memory, and retrieved memory.
2. Give controls a compute-matched neutral replay schedule while preserving memory capacity and waking action count.
3. Add neutral replay and threat rehearsal, then evaluate on held-out hazard patterns.
4. Add yoked-transfer groups that receive matched trace volumes without local donor selection.
5. Log per-agent decisions, avoidable hazard encounters, false avoidance, death times, transfer sources, and task outcomes.
6. Use multiple independent seeds, report all per-seed outcomes and distributions, and predefine founder-death and censoring rules.
7. Vary recursion depth and node budget independently while holding total replay work fixed.
8. Analyze shared-scene effects only in dreaming-enabled arms or use a design that defines comparable shared-scene exposure without ordinary dreaming.
9. Make claims only about named metrics, tested seeds, and coded model conditions.

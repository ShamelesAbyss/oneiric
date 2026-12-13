# Experimental design

## Question and scope

ONEIRIC tests whether specified memory operations change measurable behavior in a small artificial ecology. The current experiment is a controlled software ablation. It does not model sleep physiology or test for consciousness.

## Treatment conditions

Each replicate starts all 32 treatment arms from the same seed. The world, initial locations, and starting genomes therefore match within each replicate. Five binary toggles define a nominal `2 × 2 × 2 × 2 × 2` design:

| Factor | Off condition | On condition |
| --- | --- | --- |
| Dream replay | No offline replay; waking event records continue. | Bounded cue- and symbol-linked replay runs at the configured interval. |
| Waking memory exchange | Organisms retain their own stored traces. | Each receiver may copy one recent eligible nearby trace per exchange phase. |
| Experiential learning | Recall does not influence actions and action values do not update. | Cue recall and bounded action-value updates influence policy. |
| Shared dreams | No shared scene composition. | Nearby social organisms build bounded scenes from stored memory fragments during dream intervals. |
| Trace storage | Event traces are not encoded or retained. | Bounded event traces are encoded and retained. |

The original 16 treatment codes remain first and preserve their names and behavior. The appended 16 are matched trace-storage-off counterparts. These 32 codes are not five independent mechanisms: dreaming, waking exchange, and shared scenes require stored traces, and shared scenes also require ordinary dreaming. Those arms are structural-zero controls for the dependent mechanisms. Estimate shared-scene contrasts only among arms with dreaming and trace storage enabled.

All arms use the same ecology, population, update timing, configured memory capacity, and configured work bounds. Trace-storage-off arms skip episodic event encoding. Learning remains a composite toggle: when enabled it includes immediate reward-driven action-value updates, recall bias when traces are available, and trace-derived replay/shared-scene updates when those mechanisms run. The extension does not separate these learning operations. Different seeds provide independent initializations across replicates. Runtime varies with system load and remains separate from ecological outcomes.

The clean memory sequence is restricted to awake, isolated, non-shared arms: `awake-isolated-no-learning-no-trace-memory` (no traces and no learning), `awake-isolated-no-learning` (traces stored but not retrieved for action selection), and `awake-isolated-learning` (trace recall and policy updates enabled). The middle arm is encoded-but-unretrieved only in this background. With dreaming, exchange, or shared scenes enabled, stored traces can be processed even when learning is off.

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

The design now includes a trace-storage-off condition, but its learning-on variants still update Q values from immediate waking rewards. The study does not contain a compute-matched neutral replay control. Waking memory exchange has no yoked-transfer control and no explicit donor energy cost. Evaluation uses the same world-generating process rather than a held-out environment. The study has no formal statistical inference layer.

Before interpreting a performance difference as a causal effect, extend the protocol to:

1. Give controls a compute-matched neutral replay schedule while preserving waking action count.
2. Add threat rehearsal and evaluate on held-out hazard patterns.
3. Add yoked-transfer groups that receive matched trace volumes without local donor selection.
4. Log per-agent decisions, avoidable hazard encounters, false avoidance, death times, transfer sources, and task outcomes.
5. Use multiple independent seeds, report every per-seed outcome and distribution, and predefine founder-death and censoring rules.
6. Vary recursion depth and node budget independently while holding total replay work fixed.
7. Estimate shared-scene effects only among arms with both dreaming and trace storage enabled.
8. Make claims only about named metrics, tested seeds, and coded model conditions.

## Nominal arms and activation profiles

Equilibrium archives record both the original treatment code and
`active_mechanisms`, the executable profile after documented prerequisites.
The 32 nominal arms have 14 distinct eligibility profiles. That is a design
count, not a measured count of distinct behaviors. Enablement does not mean
a mechanism fired in a particular world: use the event counters for that.
Reward learning, recall, solo replay updates and shared-scene updates are
reported separately, but still share a nominal learning toggle; their
independent causal effects are not identified by this design.

# Morpheus Ascendant | executable dream habitats

A waking trace now retains its origin, tick, coordinates, food and hazard before
the organism consumes resources or pays for an encounter. A transferred record
keeps its original source. If no personal observation survives, the agent does
not invent a remembered anchor and does not run a scene.

Choose **Solo: counterfactual habitat** in the native observatory, run a
dream-enabled arm, select an organism in the waking habitat, then open
**Dream Structure** to see its latest recorded scene. Violet draws the rollout starting
with the remembered action and mint draws the alternative. Tile intensity maps
initial resources and hazards; a diamond marks the presence of waking source
data. The program does not present synthetic tile values as exact waking
measurements. Changing the mode starts a new cohort. Save first if you want to
continue your current cohort later.

## State and provenance

A scene constructs a 7 × 7 local habitat from one personal anchor and up to
seven other distinct recent observations, with deterministic procedural filler.
The neutral control places nearby observations at wrapped offsets from the
anchor. The counterfactual treatment deterministically chooses a resource shift,
a hazard front, or a mosaic combining otherwise distant observations. Food and
hazards have separate source references; generated layers have none. Source
values are immutable and kept separately from the scene state.

Two independent copies of the same scene execute eight decisions each. The
first initial action is familiar, the other is picked deterministically from
its four alternatives, and the same policy chooses subsequent actions in both.
They spend resources locally; they do not debit the waking world or each other.
Planning weights local harvest, hazard, learned action preference and keyed
noise. A step uses a maximum harvest of 0.12 and adds
`3 harvest − 0.85 hazard − 0.10 − 0.02 × non-stay action indicator`; the
0.02 charge is for attempting a non-stay action, even against an edge.

When the learning treatment permits it, the alternative must improve
synthetic utility by more than 0.07 and pass the waking safety and cue gate.
Then its waking Q-value receives at most `min(0.04, 0.20 learning_rate ×
min(0.5, advantage))`, clipped to the ordinary Q bound. Each scene records the
actual applied change; waking energy, records, and position are not rewritten.

Recent scene journals retain 256 records while lifetime counts track completed
scenes, synthetic steps and successful consolidation. Replay remains the
default and has distinct counters. Neutral and counterfactual rollouts match
nominal work **per eligible scene**. Whole-run workloads can diverge once
policies and populations differ. This is not a validation of a benefit, a
consciousness claim, or a closed-budget causal study.

## Reproduce the entry point

```text
oneiric run --seed 44041 --ticks 80 --population 16 --width 24 --height 24 --replicates 2 --dream-mode neutral --output neutral.json --svg neutral.svg
oneiric run --seed 44041 --ticks 80 --population 16 --width 24 --height 24 --replicates 2 --dream-mode counterfactual --output counterfactual.json --svg counterfactual.svg
```

The current model is `oneiric-model-morpheus-1`, factorial archive schema 6.
Older model versions remain available through their release or source ref.
No legacy artifact or user checkpoint was rewritten.

### Observed smoke run

The two commands above ran locally on Linux (two matched seeds, 80 ticks,
64 arm records per mode). Both modes executed 1,552 paired scenes (3,104
individual rollouts). Counterfactual scenes in the retained journals included
584 resource drifts, 488 mosaics and 480 hazard fronts; the neutral journals
recorded 1,552 undistorted scenes. The 32 matching no-learning arm/seed
comparisons produced identical serialized waking populations and worlds.
Learning-enabled and disabled arms together recorded 145 neutral and 175
counterfactual waking updates. These are smoke-test observations, not effect
estimates: the number of updates says nothing about whether learning helped.

### Native observatory capture

![ONEIRIC native observatory with two simulated paths through a 7 by 7 resource-drift dream](screenshots/morpheus-resource-drift.webp)

Actual Linux WGPU observatory screenshot (software Vulkan under a virtual
display), cropped to the application window. Cohort tick 80, selected organism
0, dream scene tick 72, waking anchor tick 71. In this scene the alternative
had lower synthetic utility, so no waking update was applied. This capture is
not a hardware performance result.

# Phantasos | shared dream habitats

Nearby trace-bearing participants (two to four) can enter a single mutable
habitat. A group scene starts from the same deterministic grouping and observed
fragments as historical shared replay. Each tile carries separate food and
hazard source references when an observed fragment contributed that layer.
Procedural filler has no invented waking provenance. A group with no valid
remembered position does not run a habitat. No synthetic record is represented
as a new waking observation.

## Decisions, scarcity, and evidence

The 7 × 7 scene starts each participant at its projected position relative to
the observed anchor. For eight steps, each controller reads the beginning-of-step
state and independently chooses one of the five moves using resource, hazard,
learned preference, individual crowd aversion, and deterministic keyed noise.
No participant sees another's pending choice. After all choices are fixed, the
scene resolves simultaneous claims. Food is quantized to 10,000 units per full
tile. A claim is at most 1,200 units per participant; a shared cell grants
`min(remaining, 1200 × occupants)` in total, split equally with a keyed rotation
for integer remainders. Each participant pays its own movement and hazard costs.
A contested cell means two or more claimants could not all obtain the maximum,
including when no food remained. The checkpoint validator replays the integer
ledger and confirms legal motion and allocation, rather than trusting totals alone.

When the learning gate is on, a positively returning participant with a first
harvest can strengthen its first action by at most 0.03 if that action is safe
in the waking habitat. This is a programmed consolidation rule, not evidence
of improved adaptation. Records include actual applied deltas and do not change
waking location, food, or energy. Capped journals retain 192 recent habitat
sessions; counters remember events after they fall out of the visual history.

## Controls

| Group mode | Model |
| --- | --- |
| `replay` | Historical shared fragment replay, still the default. |
| `shared-habitat` | One supply, interacting participants, personal rollout consolidation. |
| `isolated-rooms` | Each participant receives a full copy and cannot sense or affect peers; total supply is deliberately higher. |
| `partitioned-rooms` | Same total food as shared habitat, but exact per-cell quotas partition it into private rooms. Personal consolidation still applies. |
| `exchange-control` | Same partitioned rooms and executed decisions, but the waking intervention is direct bounded trace delivery rather than synthetic reinforcement. |

Direct exchange uses the current trace capacity and duplicate rules and snapshots
all outgoing traces before copying; it preserves original source IDs/ticks. The
ordinary waking exchange factor is orthogonal. Study the shared-dream arms
without that factor when isolating the direct exchange comparison. In no-learning
arms the harness executes the scene but no mode feeds back waking policy or
direct trace transfer. Shared and partitioned comparisons match decision counts
and initial group supply **per matched roster**, not necessarily for an entire
campaign once experimental feedback has changed subsequent cohorts.
The exchange-control contrast changes both social access and consolidation.
Instrumented counts are not a causal result or peer cooperation evidence.

In the native observatory choose **Group: shared habitat**, select a factorial arm
with **Shared Dreams**, run it and select an organism in **Waking World**. Open
**Shared Dreams** and scrub **scene step** to see each path and the amount of food
left at that point. Golden outlines mark simultaneous harvesters, not necessarily
successful co-operation. Private-room controls overlay separate paths and show
the combined resource total as a comparative view.

## Reproducible smoke run

```sh
for mode in shared-habitat partitioned-rooms exchange-control; do
  oneiric run --seed 44041 --ticks 68 --population 16 --width 24 --height 24 \
    --replicates 2 --shared-mode "$mode" --output "$mode.json" --svg "$mode.svg"
done
```

Observed on the Linux development host at model `oneiric-model-phantasos-1`,
archive schema 7. Two matched seeds, 64 arm records per mode.

| Mode | Scenes | Participant decisions | Contested cells | Direct transfers | Consolidations |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shared habitat | 164 | 3,488 | 177 | 0 | 151 |
| Partitioned rooms | 160 | 3,448 | 0 | 0 | 160 |
| Exchange control | 170 | 3,632 | 0 | 232 | 0 |

All 494 stored scene ledgers balanced exactly. Across all three modes, all
32 matched no-learning conditions had identical waking populations and worlds,
and matched initial resource supplies for the corresponding recorded groups.
Different event counts in learning-enabled runs do not demonstrate better
coordination, performance, or learning. Physical GPU performance was not tested.

![Four independently controlled paths in ONEIRIC's native shared-dream view](screenshots/phantasos-shared-habitat.webp)

Native Linux WGPU capture (software Vulkan) at cohort tick 68. The selected
group includes organisms 1, 5, 6 and 11; their stored scene occurred at tick 60.
This frame shows the final observed step of that scene, with 42,790 resource
quanta remaining and two recorded scarcity contests across the full eight steps.

# Ouroboros | dreams inside dreams

A nested dream starts from an executed Morpheus scene. Choose **Layers:
recursive** in the observatory, run a solo-dream treatment, select a specimen
in **Waking World**, then enter **Dream Structure**. Use the layer control to
switch between the original scene (0) and its continuations. Each child shows
its parent link, the location from which it was entered, inherited resources,
and the two paths it actually computed. Enabling layers when solo replay was
selected switches the new cohort to executable counterfactual dreams.

## Independent state and a shared decision budget

The higher-utility root path (ties choose the reference) yields its actual
terminal location and depleted food. Each child copies the resulting 7 × 7
field into an independent room, centers it on that location, and adds a
seeded bounded hazard perturbation. The food does not return to its original
quantity and the original source references remain attached to each layer.
Nothing written inside a child can mutate any ancestor field, the stored
waking observation, or the waking resource map.

Every layer executes two independent four-decision rollouts. The recorded
parent's higher-utility path supplies the next recursive state. In the flat
control every layer is a sibling derived from the same terminal root snapshot.
For the same root and slot, both modes share the first-action nominations and
random stream. Their only construction difference after layer 1 is the
inherited field and anchor. The layer count is exactly
`min(depth_cap, floor(additional_budget / 8))`. Partial layers are not executed.
Budgets are at most 64 additional decisions; depth is at most eight. Including
the original Morpheus scene, at most 80 decisions are spent per eligible
organism and interval. Recent trials retain 64 histories, not an unbounded
tree, and the archive reports lifetime counts. Checkpoint loading reconstructs
recorded motion, resource consumption, utility, and each recursive parent →
child transfer; an incompatible model is rejected without touching the file.

In both modes the same bounded learning rule can consider the mean advantage of
a nominated alternate initial action across the layers that tried it. It must
clear 0.10 utility and the nominated action must be safe in the current waking
habitat. This can change one Q value by at most 0.025 per trial, and it leaves
waking position, resources and recorded memories intact. This is independent
from the existing solo scene's own update. No part of the model measures an
organism's subjective state. A matched work budget is not an equal-benefit
guarantee: learning may cause later worlds to diverge.

## CLI

```sh
for nest in off flat-control recursive; do
  oneiric run --seed 44041 --ticks 48 --population 12 --width 24 --height 24 \
    --replicates 2 --dream-mode counterfactual --nest-mode "$nest" \
    --nest-budget 31 --nest-depth 3 --output "$nest.json" --svg "$nest.svg"
done
```

The default is `off`. At budget 31 and depth 3, each trial uses 24 additional
decisions (three complete layers). The model is `oneiric-model-ouroboros-1`,
archive schema 8. Opening previous checkpoints still requires their original
model version; earlier stable artifacts have not been replaced.

### Observed smoke run

Two seeds, 64 arm records per mode, matched initial layouts and fixed 48-tick
windows. Flat and recursive modes each ran 768 trials, 2,304 layers and 18,432
additional decisions. The waking world and population matched exactly across
all 32 no-learning comparisons. The flat control applied 106 waking
consolidations and the recursive mode applied 126 in the learning arms.
These counts describe activity, not a learning benefit.

Debug-build elapsed medians over the eight eligible no-learning arm/seed
records were 10.66 ms with nesting off, 12.37 ms in flat control, and 8.55 ms
with recursive continuation. Each mode ran once sequentially on a shared
cloud host; these noisy samples excluded archive writes and are too small and
poorly interleaved to establish runtime overhead or an ordering of speed.
Fixed decision counts are the reliable cost comparison from this run.
The CLI also rejected a deliberately oversized budget of 65 without running
an experiment.

![Actual ONEIRIC observatory at Ouroboros layer three](screenshots/ouroboros-third-layer.webp)

Native Linux WGPU capture (software Vulkan), seed 44041, organism 0. A
recorded trial was inspected from its original room down to layer three and
back without advancing the waking simulation. The application reports parent
layer two and the exact 24/31 decision budget.

# Noctilucent foundation protocol — prespecified before execution

Baseline: v0.6.0, commit 519d98f205180aadc23b0e2d917de2552adfecca.
The legacy model, checkpoint schema, archives and default desktop remain legacy.
New experimental state uses a separate model identifier and checkpoint envelope.
No migration or reinterpretation of legacy checkpoints is planned.

First vertical slice: HIPPOCAMPUS and a compact PROMETHEUS residual controller.
Working references, episodic observations, temporal/spatial edges and long-term
patterns have explicit caps. Pattern support retains actual source records;
synthetic and inferred evidence cannot enter waking retrieval. A small linear
controller is chosen for inspectability, bounded work and no ML dependencies.
It learns a contextual residual over the unchanged reactive food/hazard prior.
Adaptive sleep, branching planning and collective/evolutionary cognition remain
subsequent interventions; they will not be presented as implemented by this slice.

## Primary outcomes and controls

Primary outcome: mean frozen held-out resource utility per founder over 64 decisions,
where utility = measured harvest reward minus measured hazard cost and basal cost.
Independent seed blocks are the statistical units. Use a fixed 12-seed derivation
from master 0x4e4f4354494c0001, 12 founders, 96 waking training ticks, four independently
seeded held-out worlds per block. Report paired effects and a seed-block bootstrap
95% interval with a separate analysis RNG stream. No parameter tuning after results.

All experimental controllers receive the same recorded legacy training trajectory
(yoked exposure); acquisition is off-policy. Held-out policies and memories are
frozen. All arms get the same held-out worlds, starts, hazards and decision counts;
worlds are cloned per agent/arm so resource competition is not a confound. No arm
sees future randomness. The study tests this limited transfer setting, not online
adaptive dreaming or ecological superiority.

Arms: original memory/global values; hierarchical memory/global values;
original memory/contextual residual; hierarchical/contextual residual;
hierarchical/contextual with contextual parameters frozen during acquisition;
hierarchical/contextual with a spatially displaced retrieval query (negative control).
Memory and controller interventions are independently selectable. Frozen means
contextual weights frozen, not a claim that the legacy training organism never learned.
Positive controls: known contextual reward reversals and spatial threat/resource
association fixtures must change the correct inspected score; tests do not count as
held-out empirical findings. Archive exact per-seed outcomes, configurations, budgets,
protocol and model identifiers; audit by full deterministic regeneration.

No consciousness, biological sleep, intelligence or cooperation claim is tested.
Later milestones need separate registered experiments and model revisions.

Memory allocation in registered arms: 16 episodic records plus four patterns with
at most four source records each (at most 32 retained observations, matching the
legacy 32-record cap). Graph metadata and controller storage are additional costs
and must be measured separately. Retrieval traverses at most one graph hop.
Probes have a fixed non-mortal 64-decision horizon: actual energy, last action and
previous reward may update as context; weights and episodic stores remain frozen.
The score uses the engine reward proxy: -0.1 per decision, +1 per measured harvest,
-1 per sampled threat encounter. It is not a survival or energy-efficiency outcome.

The four held-out arenas are keyed separately per founder inside each seed block;
all arms receive exactly those same arenas and starts. Raw founder/case utilities
and arena seeds are archived alongside block means. The five bootstrap intervals
are pointwise, exploratory summaries, without multiplicity adjustment. No claim
of established general intelligence or ecological survival follows from them.

Storage clarification: the 32-record comparison is the policy-retrievable observation
budget. The experimental wrapper also retains the legacy waking trace ledger for
source compatibility and recording; hierarchical retrieval does not consult that
ledger in addition to its own store. These extra recording copies, graph metadata,
and parameters are real overhead, included in serialized-size/resource measurements.
The study does not claim matched resident bytes or matched CPU instruction counts.

# Mathematical model

## Ecological state

The world is a toroidal grid with width `W` and height `H`. A cell `(x, y)` wraps coordinates modulo `W` and `H`. Each cell has food quantity `F(x,y) ∈ [0,1]` and fixed hazard intensity `Z(x,y) ∈ [0,0.2]`. Initialization derives a pseudo-random stream from the master seed and cell index. At each tick, a cell with keyed probability `0.055` gains between `0.12` and `0.24` food, capped at `1`.

An organism has a location, energy `E`, age, genome, five action values `Q[a]`, and up to `M` event memories when trace storage is enabled. Actions are stay, north, east, south, and west. The genome stores exploration `ε`, risk sensitivity `ρ`, sociality `σ`, and learning rate `α`.

## Action selection

For candidate action `a` and destination cell `s'`, base utility is

\[
U_0(a)=1.8F(s')-Z(s')(1.8+3.5\rho)-0.045\,\mathbf{1}[a\ne\text{stay}].
\]

When experiential learning is enabled, the score adds an action-value estimate. Cue-matched memory recall contributes only when trace storage is enabled:

\[
U(a)=U_0(a)+0.35Q[a]+0.08A[a,c]+\eta_a,
\]

where `c` is the destination cue and `A[a,c]` is recalled valence weighted by salience and freshness. Keyed exploration noise `ηₐ` is bounded by the genome’s exploration value. Ties follow the fixed action order.

For memory `m`, cue-matched recall applies freshness `1 / (1 + 0.002 age_m)` and contributes `salience_m × valence_m × freshness` to its recorded action. When the trace-storage factor is off, no event memories are encoded or retained, and this recall term is zero. With storage on, the memory store multiplies salience by `0.997` per waking tick and removes records below `0.025`. New records evict the oldest trace when the configured capacity is full.

## Energy and waking updates

Each step costs `0.10` energy. If the destination contains at least `0.12` food, the organism consumes `0.12`, gains `0.72` energy, and receives reward `+1`. A hazard event occurs when a keyed uniform draw is below `0.35 × Z(s')`; it removes `1.35` energy and contributes reward `−1`. Energy is clamped to `[−4, 16]`. Organisms with nonpositive energy or age `2,000` are removed.

The waking reward proxy is

\[
r=\mathbf{1}[\text{food consumed}]-\mathbf{1}[\text{hazard event}]-0.10.
\]

When learning is enabled, the selected action value changes by a bounded delta rule:

\[
Q[a]\leftarrow \operatorname{clip}(Q[a]+\alpha(r-Q[a]),-4,4).
\]

Every thirty ticks, an organism with energy at least `8` may reproduce with keyed probability `0.035`, if population is below four times its initial size. The parent pays `3.4` energy, and the child starts with `3.4`. Genome traits receive small bounded mutations; the child inherits the parent’s learning rate plus uniform noise in approximately `[-0.012, 0.012)`, clipped to `[0.01, 1]`. The noise, not the inherited rate, is scaled. Parent IDs are retained.

## Programmed dream replay

When dreaming and trace storage are enabled, each organism with stored memories replays every `D` ticks. A starting trace index is derived from seed, tick, and organism ID. Replay follows at most one next trace per node, preferring a trace with the same symbol and otherwise a trace with the same cue. A trace index is visited at most once per session.

If `d_max` is the recursion-depth bound and `B` is the per-organism replay-node budget, each replay satisfies

\[
0\le d\le d_{\max},\qquad N_{\text{nodes}}\le B.
\]

A threat-tagged replay applies a small negative adjustment to its recorded action value. Other traces apply a bounded reward-proxy adjustment. These updates occur only when learning is enabled. Each visited node stores the source memory ID, cue, action, symbol, tick, parent node, and recursion depth.

## Waking memory exchange

At configured intervals, each organism considers other living agents with an eligible trace. Donors must have sociality `σ ≥ 0.25` and be within toroidal Manhattan distance six. Each receiver chooses the closest eligible donor; ties sort by donor ID. At most one newest trace transfers to each receiver per exchange phase. Duplicate memories are skipped. A transferred trace’s salience is multiplied by `0.8`, and its original source ID remains attached.

This protocol does not match contact opportunities across individually selected agents, impose a yoked-transfer control, or subtract an explicit donor energy cost. These controls remain future work.

## Shared-dream composition

A shared scene is composed at a dream interval only when dreaming, shared dreams, and trace storage are enabled. Eligible organisms have sociality `σ ≥ 0.25`. The simulation processes candidate anchors in organism-ID order. It groups each unassigned anchor with up to three unassigned eligible organisms whose toroidal Manhattan distance from that anchor is at most six. This forms disjoint groups of two to four; an organism cannot join two scenes at the same interval.

Each participant contributes up to two most-recent stored memories. The pooled candidates are ranked by descending salience, then descending creation tick, contributor ID, and memory ID. The first `B` become scene fragments, where `B` is the configured dream-node budget. Empty fragment pools produce no scene. This process creates at most `1,024` sessions per interval.

A fragment records its current contributor, original source ID, memory ID, cue, action, valence, salience, and symbol. It remains in the serialized shared-scene record and is not inserted into another organism’s waking memory store. This separates shared-scene composition from waking memory exchange.

If experiential learning is enabled, each participant receives one fixed policy update per scene fragment. For fragment `f` and its recorded action `a_f`, the update is

\[
\Delta Q[a_f]=\begin{cases}
-0.06\max(0,s_f), & c_f=\text{Threat},\\
0.018v_fs_f, & \text{otherwise},
\end{cases}
\qquad Q[a_f]\leftarrow\operatorname{clip}(Q[a_f]+\Delta Q[a_f],-4,4),
\]

where `s_f` is fragment salience, `v_f` is valence, and `c_f` is cue. The fragment action index is bounded to the five available actions. The learning flag is saved with the session. Shared dreams cannot occur when ordinary dreaming or trace storage is disabled, so shared-dream-on arms in either condition are structural inert controls.

Shared session history retains at most `20,000` sessions per simulation. A session contains at most four participants and at most `B` fragments. These limits bound retained data and scene composition. They do not set a time budget for the entire run.

## Factorial controls and outcomes

The runner evaluates all combinations of five binary toggles: offline replay, waking memory exchange, experiential learning, shared dreams, and trace storage. This is a nominal `2 × 2 × 2 × 2 × 2` set of 32 treatment codes. The original 16 codes and their ordering are preserved; the 16 trace-storage-off counterparts follow them. All arms within a replicate use the same seed, initial world, and initial population. A new replicate seed is derived from the master seed and replicate index.

Dreaming, waking exchange, and shared scenes require trace storage; shared scenes also require dreaming. These dependencies create structural-zero conditions. Estimate shared-scene contrasts only among arms with dreaming and trace storage enabled. The five labels do not make the mechanisms causally independent.

The clean three-condition trace-memory comparison uses awake, isolated, non-shared arms: no traces and no learning; traces stored without retrieval or learning; traces stored with recall and learning. The learning toggle remains composite: it controls immediate reward-driven Q updates, recall bias when traces are available, and replay/shared-scene updates when those mechanisms run. The design does not identify these learning components separately. Trace-storage-off with learning on still permits immediate reward-driven Q updates, so it is not a no-learning condition.

The archive reports:

- **Founder survival fraction:** living members of the initial cohort divided by initial population. Descendants do not count as founder survivors.
- **Final population:** living founders plus descendants.
- **Food per initial agent** and **threat events per initial agent:** cumulative counters normalized by initial population.
- **Mean energy** and **mean memory count among survivors:** conditional on survival.
- **Genome trait bins:** number of distinct four-trait genome bins among living organisms. This is not behavioral diversity.
- **Extinction tick:** first tick at which all organisms are dead, or null when not observed. After extinction, food regrowth and zero-population telemetry continue.
- **Replay, recursion, exchange, and shared-scene counts:** mechanism outputs and computational-work indicators.
- **Deterministic work units:** ticks multiplied by initial population, plus recorded replay nodes, exchange copies, and shared fragments. This is an operation proxy, not an instruction count.
- **Runtime:** wall-clock microseconds for profiling only; it varies with the host.

A recurring code is one whose replay counter reaches three. This is a software threshold, not evidence of shared semantic meaning. A complete comparison should include more seeds, per-seed distributions, held-out world patterns, neutral-replay controls, and information-matched transfer controls.

## Reproducibility boundary

Random streams use the named SplitMix64 implementation and stable semantic keys. Agent choice is parallel and indexed; state mutation is serialized in stable vector order. Archives record model and RNG versions, config, seeds, telemetry, and terminal states. Shared-dream history is part of the serialized simulation state.

Equilibrium changes model semantics. New archives identify `oneiric-model-equilibrium-1` and schema 3; v0.3.0 checkpoints are rejected by this model instead of silently continuing under new rules. Preserve the previous executable for historical replication.

The implementation uses `f32` arithmetic. It targets repeatability for the same model and compatible Rust floating-point runtime, not bit identity across all CPU architectures, compiler optimizations, or graphics drivers. GPU rendering is observational and does not participate in random-number generation or ecological state updates.

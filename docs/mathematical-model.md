# Mathematical model

## Ecological state

The world is a toroidal grid with width `W` and height `H`. A cell `(x, y)` wraps its coordinates modulo `W` and `H`. Each cell has resource quantity `F(x,y) ∈ [0,1]` and fixed hazard intensity `H(x,y) ∈ [0,0.2]`. Initialization derives a pseudo-random stream from the master seed and cell index. At each tick, a cell with a keyed probability of `0.055` gains between `0.12` and `0.24` resource, capped at `1`.

An organism has location, energy `E`, age, a genome, five action values `Q[a]`, and up to `M` event traces. Its five actions are stay, north, east, south, and west. Its genome stores exploration `ε`, risk sensitivity `ρ`, sociality `σ`, and a learning rate `α`.

## Action selection

For candidate action `a` and resulting cell `s'`, the base utility is:

\[
U_0(a)=1.8F(s')-H(s')(1.8+3.5\rho)-0.045\,\mathbf{1}[a\ne\text{stay}].
\]

When experiential learning is enabled, the score adds an action-value estimate and cue-matched memory recall:

\[
U(a)=U_0(a)+0.35Q[a]+0.08A[a,c]+\eta_a,
\]

where `c` is the candidate tile’s cue, `A[a,c]` is the sum of matching memory valence weighted by salience and a recency factor, and `η` is keyed exploration noise bounded by the genome’s exploration value. Ties follow the fixed action order.

For memory `m`, cue-matched recall applies freshness `1 / (1 + 0.002 age_m)` and contributes `salience_m × valence_m × freshness` to its recorded action. The memory store multiplies each salience by `0.997` per waking tick and removes records below `0.025`. New records evict the oldest trace if the configured capacity is full.

## Energy and experiential updates

Each step pays basal energy `0.10`. If the destination has at least `0.12` food, the organism consumes `0.12`, gains `0.72` energy, and receives reward `+1`. A hazard event occurs when a keyed uniform draw is below `0.35 × H(s')`; it removes `1.35` energy and contributes reward `−1`. Energy is clamped to `[−4, 16]`, then organisms with nonpositive energy or age `2,000` are removed. Resource collection and threat encounters are recorded in organism and group counters.

The waking reward proxy is:

\[
r=\mathbf{1}[\text{food}]-\mathbf{1}[\text{hazard}]-0.10.
\]

When learning is enabled, the selected action value changes by a bounded delta rule:

\[
Q[a]\leftarrow \operatorname{clip}(Q[a]+\alpha(r-Q[a]),-4,4).
\]

Every thirty ticks, an organism with energy at least `8` may reproduce with keyed probability `0.035`, provided the population is below four times its initial size. The parent pays `3.4` energy. The child starts with `3.4` energy. Its genome traits receive small bounded mutations, and its parent ID is saved.

## Programmed dream replay

An enabled organism runs replay every `D` ticks if it has at least one memory. A starting trace index is derived from the seed, tick, and organism ID. The replay follows at most one next trace per node, preferring a trace with the same symbol and otherwise a trace with the same cue.

If `d_max` is the configured recursion-depth bound and `B` is the per-organism replay node budget, every replay satisfies:

\[
0\le d\le d_{\max},\qquad N_{\text{nodes}}\le B.
\]

A threat-tagged replay applies a small negative adjustment to its recorded action value; other traces apply a bounded reward-proxy adjustment. Those updates happen only when the learning toggle is enabled. Each visited node records the source memory ID, cue, action, symbol, tick, parent node, and recursion depth. This allows the observatory to display the executed replay tree.

## Memory exchange

At configured intervals, each organism considers other living agents with an eligible trace. Candidates must be within toroidal Manhattan distance six, and the donor must have `σ ≥ 0.25`. The receiver chooses the closest candidate; ties sort by donor ID. At most one newest trace is copied to each receiver in one exchange phase. Duplicates are skipped. A copied trace’s salience is multiplied by `0.8`, and the original source ID remains attached.

This protocol is deliberately simple. It does not match contact opportunities across individually selected agents, impose a yoked-transfer control, or subtract an explicit donor energy cost. Group exchange effects therefore remain a hypothesis to test with future controls.

## Factorial controls and outcomes

The experiment runner evaluates every combination of three binary factors: offline dream replay, local memory exchange, and experiential policy learning. This yields eight arms. All arms in a replicate share the same seed, initial world, and initial population generation. A new replicate seed is derived from the master seed and replicate index.

The archive reports:

- **Founder survival fraction:** living organisms from the initial cohort divided by initial population. Descendants do not count as founder survivors.
- **Final population:** current living founders plus descendants.
- **Food per initial agent** and **threat events per initial agent:** cumulative counts normalized by the initial cohort size.
- **Mean energy** and **mean trace count among current survivors:** survivor-only summaries, so they are interpreted alongside founder survival.
- **Behavioral diversity:** count of distinct four-trait genome bins among living organisms.
- **Replay, recursion, exchange, and recurring-code counts:** mechanism outputs and computational work indicators.
- **Deterministic work units:** ticks multiplied by initial population, plus recorded dream nodes and exchanged traces. This is an operation proxy, not a measured instruction count.
- **Runtime:** wall-clock microseconds for profiling only; it is not reproducible.

A recurring code is one whose replay counter reaches three. The threshold is a software definition. This measure does not establish that organisms formed a shared symbolic meaning. A complete scientific comparison should include more seeds, per-seed distributions, held-out world patterns, neutral-replay controls, and transfer controls matched for information volume.

## Reproducibility boundary

Random streams use the named SplitMix64 implementation and stable semantic keys. Agent choice is parallel and indexed; state mutation is serialized in stable vector order. Archives record model and RNG versions, config, seeds, telemetry, and complete terminal states. The benchmark reports deterministic state fingerprints separately from elapsed time.

The implementation uses `f32` arithmetic. It targets repeatability for the same model and compatible Rust runtime, not bit-identical outcomes across all CPU architectures, compiler optimizations, or graphics drivers. GPU rendering is observational and is not part of random-number generation or ecological state updates.

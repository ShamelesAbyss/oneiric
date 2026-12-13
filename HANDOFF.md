# ONEIRIC handoff

Updated: 2026-12-13

## Project and repository

- Worktree: `/home/ubuntu/oneiric`, branch `main`.
- Public repository created for this task: <https://github.com/ShamelesAbyss/oneiric>.
- Remote `origin` targets this repository. Its existing four branding commits are being preserved by an unrelated-history merge; the original identity guide and SVG banner/mark are retained under `docs/brand/`.
- User requested frequent verified pushes and this handoff. At each stable point, update this document, verify the relevant build/tests, commit, and push `main`.
- Never commit credentials. Keep changes within this repository.

## Implemented in the first checkpoint

- Rust 2024 core with a named keyed SplitMix64 RNG, Rayon policy evaluation, stable sequential mutation, and serialized checkpoints.
- Toroidal food/hazard world, energy updates, bounded reproduction, living/dead lineage records, cue-linked memories, salience decay, local memory transfer, bounded replay, and saved parent-linked dream nodes.
- Eight matched-seed treatment combinations for dreams × memory exchange × policy learning, outcome summaries, population telemetry, benchmark state fingerprints, and SVG plot generation.
- Native eframe desktop application explicitly configured for WGPU rendering. The interface provides 2D and perspective-orbit views, selection, controls, speed, frame profiling, draw-instance budget, memory and dream explorers, lineage, checkpoint save/load, and a background factorial run.
- CLI `run`, `init`, and `resume`; README, architecture/math/protocol documentation, Mermaid+PNG architecture diagram, original SVG logo, MIT license, CI and tagged release workflows.

## Verification

- Local ARM64 Linux Rust 1.97.1 environment. `cargo fmt --all -- --check` passed.
- `cargo test --all-targets --locked` passed: 11 tests, including cross-thread-count serialized-state equivalence and checkpoint/resume equivalence. The fixed-seed benchmark ran four seeds; runtime values are diagnostics, not scientific outcomes.
- `cargo clippy --all-targets --locked -- -D warnings` passed.
- The app and UI compile, but the GUI has not been visually launched in a desktop session in this environment.
- The implementation is committed locally as `592b077`. Its first push was rejected as non-fast-forward because the remote had the earlier branding-only history. The unrelated-history merge is in progress, the current README has been selected and will link the preserved brand guide, and the original brand assets are staged for retention. GitHub Actions has not run yet.

## Next agent actions

Finish staging the resolved README, this handoff, and retained `docs/brand/` files; complete the merge commit and push `main`. A five-minute cooldown after the last successful local build has elapsed. Inspect the actual Linux and Windows Actions results; if CI fails, document the failure and wait five minutes before the next build/retry. Before tagging a release, confirm both x64 packages and SHA-256 sidecars were produced and verify the checksums; the local machine is ARM64 Linux.

After the first hosted checkpoint is green, implement an explicit shared dream environment linking group fragments (separate from local memory exchange), plus procedural visual flecks tied only to actual world state. Add tests, update the docs/handoff, verify the build, and push another stable checkpoint. Future research controls include compute-matched neutral replay, no-memory and yoked-transfer arms, held-out hazards, multiple seeds with per-seed distributions, and richer event logs.

## Interpretation and implementation boundaries

“Dream” is programmed offline replay of stored traces. Numeric valence is a proxy; there is no consciousness measure. Recurring codes have a transparent frequency threshold and carry no inferred meaning. The present perspective view is a CPU state-derived projection rasterized through eframe’s WGPU backend; it is not a GPU physics engine or a 3D mesh scene. Current results describe only the run configuration and seed, not biological sleep or minds.

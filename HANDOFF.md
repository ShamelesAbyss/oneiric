# ONEIRIC handoff

Updated: 2026-12-13

## Repository and current worktree

Worktree: `/home/ubuntu/oneiric`, branch `main`. The public repository is <https://github.com/ShamelesAbyss/oneiric>. Main points to `d759f05`. Original branding commits and files under `docs/brand/` remain preserved. The source/control increment is pushed; the local working tree contains README and handoff status updates that are not yet committed. The latest published desktop packages remain v0.2.0.

Keep changes inside ONEIRIC and do not commit credentials. Honor the requested five-minute interval between build/check operations and before CI-triggering pushes. Inspect actual hosted results before reporting a push or release as successful.

## Published v0.2.0 release

Release: <https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.2.0>. Native release run [49098097867](https://github.com/ShamelesAbyss/oneiric/actions/runs/49098097867) passed for Linux x64 and Windows x64, and its publication job succeeded. Downloaded archives passed SHA-256 sidecar verification. The Linux archive contains an x86-64 ELF executable; the Windows archive contains an x86-64 PE executable.

| Package | Download | SHA-256 |
| --- | --- | --- |
| Linux x64 tarball | [oneiric-linux-x64.tar.gz](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-linux-x64.tar.gz) | `0caee4915e2b40eb5bebadd268b22df2696d90bc1962f297bc9db66519e7fac4` |
| Windows x64 ZIP | [oneiric-windows-x64.zip](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-windows-x64.zip) | `d4ce94e312b44712869a979ee44141f4a5c5200fda90cc5de8577e60ac394068` |

The earlier [v0.1.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.1.0) remains available. Its packages were also checksum-verified.

## Implemented v0.3.0 research control

The source package and model version are now `0.3.0` / `oneiric-model-0.3.0`. This increment adds a trace-storage factor to the experiment, preserving the original 16 treatment names and order before appending 16 matched no-trace-storage arms. Legacy serialized treatments default the new flag to storage enabled. Experiment archive schema is version 2.

Trace-storage-off conditions skip event encoding, recall, replay, waking exchange, and shared-scene composition. The learning toggle remains composite: immediate reward-driven Q updates still operate when learning is enabled, while recall and trace-derived updates need stored traces. The clean three-condition comparison is limited to awake, isolated, non-shared arms: no traces/no learning; traces stored without recall or learning; traces stored with learning. The design does not separate recall from Q-value learning.

The README, mathematical model, architecture notes, and experimental protocol describe the new factor and its structural dependencies. The GUI exposes trace storage and a 32-arm matched-seed run. CLI treatment parsing accepts all 32 codes.

## Verification status

`cargo test --all-targets` passed all 21 tests and refreshed the lockfile for package version 0.3.0. `cargo test --all-targets --locked` also passed all 21 tests. The four-seed benchmark produced matching state fingerprints in both runs:

| Seed | State fingerprint |
| ---: | --- |
| 44041 | `5c0f9323fe6fe086` |
| 44042 | `02c1ac83475eb851` |
| 44043 | `b89c171c67b19681` |
| 44044 | `5e15474eebda8430` |

`cargo clippy --all-targets --locked -- -D warnings` passed. `cargo fmt --all -- --check` and `git diff --check` passed. Hosted CI run [49104880731](https://github.com/ShamelesAbyss/oneiric/actions/runs/49104880731) passed for `d759f05` on Ubuntu and Windows. The v0.3.0 native release has not been published yet. The GUI has not been visually launched in a desktop session.

## Next steps

1. Commit and push the README/handoff status update after the requested interval. Verify Ubuntu and Windows hosted CI for its exact commit.
2. After that documentation commit passes CI and the requested cooldown elapses, tag `v0.3.0` to build and publish the binaries. Download both assets, verify their sidecars and binary types, and update README release links and hashes.
3. Next research extensions: compute-matched neutral replay, held-out hazard patterns, yoked transfer, per-agent event logs, and per-seed outcome distributions. Do not claim empirical findings or consciousness.

## Interpretation boundaries

“Dream” means programmed offline replay over stored traces. Valence is a numeric reward proxy, not felt emotion. Shared scenes are bounded trace composition, not evidence of conscious sharing. Current findings describe only the tested code, configurations, seeds, and recorded metrics. The perspective view is a state-derived projection through eframe’s WGPU backend, not a full 3D mesh renderer or GPU physics engine.

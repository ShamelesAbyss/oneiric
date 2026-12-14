# ONEIRIC handoff

Updated: 2026-12-14

## Owner stop condition

Publish v0.6.0 and its notes as latest stable, verify packages/checksums, then pause.
The owner explicitly requested stopping local ONEIRIC windows. Do not launch more
local observation or profiling windows or continue campaign work after publication
without a new request.

## Living Dreamscape work

The current campaign adds procedural read-only phenotypes, stable-ID interpolation,
field layers, inspectable telemetry and memories, selectable retained ancestry,
and a measured small-cohort dispatch/donor-search optimization. Model and archive
versions remain unchanged. See `docs/living-dreamscape-audit.md` for measurements
and scope. The owner additionally reported RUN side-display jumping; its cause was
the field-packet row disappearing for one update whenever the texture cache was
invalidated. That row is now permanent and live instrument geometry is regression
covered. Do not reintroduce data-dependent row presence in the RUN rail.

## Repository and release checkpoint

Use branch `main` of the public <https://github.com/ShamelesAbyss/oneiric>. The v0.5.0 Ridge Observatory checkpoint includes [release notes](docs/releases/v0.5.0.md), [Ridge Check methodology](docs/research/ridge-confirmation.md), and the native evidence desk. The distribution manifest provides the exact source SHA, per-platform package qualification, and checksums. The original branding and historical releases remain preserved.

The notes below document historical v0.3.0 validation, not the current main checkout.

Keep changes inside ONEIRIC and do not commit credentials. Honor the requested five-minute interval between build/check operations and before CI-triggering pushes. Inspect actual hosted results before reporting a push or release as successful.

## Published v0.3.0 release

Release: <https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.3.0>. Native release run [49108349673](https://github.com/ShamelesAbyss/oneiric/actions/runs/49108349673) completed successfully and published Linux x64 and Windows x64 packages. Both downloaded packages passed their SHA-256 sidecar checks.

| Package | Download | SHA-256 |
| --- | --- | --- |
| Linux x64 tarball | [oneiric-linux-x64.tar.gz](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-linux-x64.tar.gz) | `6960673016ff9db6f5ccfa2440efd62f587fea744aa453122eeaa8f3af45e716` |
| Windows x64 ZIP | [oneiric-windows-x64.zip](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.3.0/oneiric-windows-x64.zip) | `e16dec147e63271eab9b19e19d8613d3ceb73d82f451b370d9a8782559fd4e1f` |

`file` identified the Linux executable as ELF 64-bit x86-64 and the Windows executable as PE32+ x86-64. The earlier [v0.2.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.2.0) remains available. Its Linux SHA-256 is `0caee4915e2b40eb5bebadd268b22df2696d90bc1962f297bc9db66519e7fac4`; Windows SHA-256 is `d4ce94e312b44712869a979ee44141f4a5c5200fda90cc5de8577e60ac394068`. The [v0.1.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.1.0) is also available.

## Implemented v0.3.0 research control

The source package and model version are `0.3.0` / `oneiric-model-0.3.0`. This increment adds a trace-storage factor to the experiment, preserving the original 16 treatment names and order before appending 16 matched no-trace-storage arms. Legacy serialized treatments default the new flag to storage enabled. Experiment archive schema is version 2.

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

`cargo clippy --all-targets --locked -- -D warnings` passed. `cargo fmt --all -- --check` and `git diff --check` passed on the source checkpoint. Hosted CI [49104880731](https://github.com/ShamelesAbyss/oneiric/actions/runs/49104880731) passed for source commit `d759f05` on Ubuntu and Windows. Follow-up CI [49106848419](https://github.com/ShamelesAbyss/oneiric/actions/runs/49106848419) passed for release-target commit `3457213` on Ubuntu and Windows. Native release run [49108349673](https://github.com/ShamelesAbyss/oneiric/actions/runs/49108349673) published v0.3.0 successfully. The released archives and executable formats were checked locally. The GUI has not been visually launched in a desktop session.

## Next steps

1. Run `git diff --check`, commit and push the README/handoff release notes after the requested five-minute interval. Verify CI for the exact documentation commit before further CI-triggering actions.
2. Research extensions: compute-matched neutral replay, held-out hazard patterns, yoked transfer, per-agent event logs, and per-seed outcome distributions. Keep treatment dependencies explicit and do not claim empirical findings or consciousness.

## Interpretation boundaries

“Dream” means programmed offline replay over stored traces. Valence is a numeric reward proxy, not felt emotion. Shared scenes are bounded trace composition, not evidence of conscious sharing. Current findings describe only the tested code, configurations, seeds, and recorded metrics. The perspective view is a state-derived projection through eframe’s WGPU backend, not a full 3D mesh renderer or GPU physics engine.

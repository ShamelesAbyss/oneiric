# ONEIRIC handoff

Updated: 2026-12-13

## Repository and standing workflow

Worktree: `/home/ubuntu/oneiric`, branch `main`. The public repository is <https://github.com/ShamelesAbyss/oneiric>. Remote `origin` targets this repository. Original branding commits and files under `docs/brand/` remain preserved. The stable remote source checkpoint is commit `c05f305`; the earlier binary release is tagged `v0.1.0`.

The user requests frequent verified pushes and a handoff at each stable point. Keep changes inside ONEIRIC and do not commit credentials. Observe at least five minutes between build/check operations and wait at least five minutes after the last local build/check before a CI-triggering push. Inspect hosted CI before reporting success.

## Published v0.1.0 release

Release: <https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.1.0>. Native release run `49091010371` passed for Linux x64 and Windows x64 and published both packages with SHA-256 sidecars. Both downloaded archives passed sidecar verification. The Linux package contains an x86-64 ELF executable; the Windows package contains an x86-64 PE executable.

| Package | SHA-256 |
| --- | --- |
| Linux tarball | `61ab39da89430d8882e86b09b7b28b493d2eeaa67cc521f0e7df913b4dcb2c08` |
| Windows ZIP | `e68cc84f35c6abce8ba9aa0f3fbcc276f9a825ae9328d49c0de8fb3fb69c1d4c` |

CI run `49089976337` passed on Ubuntu and Windows before release. Earlier run `49088975214` also passed. GitHub’s Node.js 20 deprecation warnings were non-failing.

## Current local shared-dream checkpoint

The uncommitted source package/model version is `0.2.0`. It adds deterministic shared-scene composition with spatial groups, contributor and source provenance, bounded memory fragments, optional action-value updates, serialized session history, counters, and a 16-condition nominal factorial design. Shared scenes require ordinary dreaming. When dreaming is disabled, the corresponding shared-toggle arms are inert. The research documents explain this dependency and restrict shared-scene contrasts to dreaming-enabled arms.

The observatory adds a shared-session view and deterministic food-linked flecks. Flecks derive from actual food state and count toward the draw budget. They are renderer samples, not simulated resources. README, model equations, experimental protocol, architecture notes and diagram, CLI descriptions, and tests have been updated. The README links directly to the verified v0.1.0 packages and checksum files.

`cargo fmt --all` completed. After limiting the shared-session timeline to 16 entries, `cargo test --all-targets --locked` passed all 15 tests and `cargo clippy --all-targets --locked -- -D warnings` passed. The four-seed reproducibility benchmark emitted the same fingerprints as before that display-only adjustment. `cargo fmt --all -- --check` and `git diff --check` passed. Commit `c05f305` is pushed. Hosted CI run [49095076955](https://github.com/ShamelesAbyss/oneiric/actions/runs/49095076955) completed successfully on `ubuntu-22.04` and `windows-latest`, including formatting, all-target tests, strict Clippy, and release builds. A v0.2.0 package release remains pending. The desktop GUI has not been visually launched in a desktop session.

## Next steps

1. Update and push this handoff after the required five-minute interval from the last CI status check. Inspect the resulting Actions run before reporting it complete.
2. Keep release `v0.1.0` intact. The shared-dream source has passed hosted CI; after the required five-minute cooldown, tag `v0.2.0` to build and publish updated Linux and Windows packages with SHA-256 sidecars.
3. Verify both v0.2.0 assets and sidecars from the actual release workflow. If any build fails, document the failing job and wait five minutes before retrying.

## Interpretation and implementation boundaries

“Dream” is programmed offline replay of stored traces. Numeric valence is a reward proxy, not a felt emotion. Shared scenes are bounded memory-fragment composition and optional policy updates; they do not imply conscious sharing. Recurring codes use an explicit frequency threshold and carry no inferred meaning. The perspective view is a state-derived projection rasterized through eframe’s WGPU backend, not a full 3D mesh renderer or GPU physics engine. Findings describe only the configured simulation, seeds, and recorded metrics.

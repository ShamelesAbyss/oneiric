# ONEIRIC handoff

Updated: 2026-12-13

## Repository and stable checkpoint

Worktree: `/home/ubuntu/oneiric`, branch `main`. The public repository is <https://github.com/ShamelesAbyss/oneiric>. Original branding commits and files under `docs/brand/` remain preserved. Main is at commit `7e5f389`, tagged `v0.2.0`. The current local changes update this handoff and README with the verified release details; they have not yet been committed.

Keep changes inside ONEIRIC and do not commit credentials. Honor the requested five-minute interval between build/check operations and before CI-triggering pushes. Inspect actual hosted results before reporting a push or release as successful.

## Published v0.2.0 release

Release: <https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.2.0>. Native release run [49098097867](https://github.com/ShamelesAbyss/oneiric/actions/runs/49098097867) passed for Linux x64 and Windows x64, and its publication job succeeded. The downloaded archives passed their SHA-256 sidecars. The Linux archive contains an x86-64 ELF executable; the Windows archive contains an x86-64 PE executable.

| Package | Download | SHA-256 |
| --- | --- | --- |
| Linux x64 tarball | [oneiric-linux-x64.tar.gz](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-linux-x64.tar.gz) | `0caee4915e2b40eb5bebadd268b22df2696d90bc1962f297bc9db66519e7fac4` |
| Windows x64 ZIP | [oneiric-windows-x64.zip](https://github.com/ShamelesAbyss/oneiric/releases/download/v0.2.0/oneiric-windows-x64.zip) | `d4ce94e312b44712869a979ee44141f4a5c5200fda90cc5de8577e60ac394068` |

The earlier [v0.1.0 release](https://github.com/ShamelesAbyss/oneiric/releases/tag/v0.1.0) remains available. Its packages were also checksum-verified.

## Shared-dream milestone

The v0.2.0 source adds deterministic spatial group formation, bounded shared scenes, fragment contributor and source provenance, optional policy updates, serialized session history, telemetry, and a 16-condition nominal factorial design. Shared scenes require ordinary dreaming; the matching arms with dreaming disabled are inert. The math and experiment docs explain this dependency and advise analyzing shared-scene contrasts only among dreaming-enabled arms.

The observatory includes a shared-session view and deterministic food-linked flecks. Flecks derive from current food state, count toward the draw-instance budget, and are renderer samples rather than simulated resources. The architecture source and rendered diagram use the obsidian/ultraviolet palette.

## Verification

`cargo fmt --all -- --check` passed. `cargo test --all-targets --locked` passed all 15 tests. `cargo clippy --all-targets --locked -- -D warnings` passed. The four-seed reproducibility benchmark emitted identical fingerprints before and after a display-only limit change; timings are diagnostic only.

Hosted CI run [49095076955](https://github.com/ShamelesAbyss/oneiric/actions/runs/49095076955) passed on Ubuntu and Windows for source commit `c05f305`. Run [49096616153](https://github.com/ShamelesAbyss/oneiric/actions/runs/49096616153) passed on both platforms for `7e5f389`. The v0.2.0 release jobs and publish step passed in run `49098097867`.

The GUI has not been visually launched in a desktop session. CI verifies compilation, tests, and linting; it does not verify interactive visuals or physical GPU behavior.

## Next research work

Use [the experimental-design follow-up protocol](docs/experimental-design.md) as the roadmap. The next substantial study improvements are no-memory and encoded-but-unretrieved controls, compute-matched neutral replay, yoked memory transfer, held-out hazard patterns, per-agent event logs, and per-seed distributions. Do not present current simulation outcomes as empirical findings or evidence of consciousness.

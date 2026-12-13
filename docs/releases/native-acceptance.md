# Native acceptance checklist

1. Verify the archive against the SHA-256 sidecar and manifest. Install nothing;
   extract the portable archive to a writable user directory.
2. Run `oneiric --version` (Windows: `oneiric.exe --version`). Expect 0.4.0.
3. Launch the binary. The title should say ONEIRIC and show Aetherium around a
   violet/teal measured terrain. Classic 2D and 3D views are still accessible.
4. Click **Run**, then **Pause**. Watch the tick and telemetry update. Wheel
   toward an organism, drag to pan, and click a specimen.
5. Use **Enter dream** or **Group** on a dream-capable cohort, and **F9** to
   hide and restore the instruments. Do not expect an empty cohort to invent
   memories: when necessary, run until a known dream has executed.
6. **Save** to a new test checkpoint, step, and **Load**. The saved tick should
   return. Don't point the test at an existing research archive you need to keep.
7. Turn off **Ambient motion** if you want a stationary observatory.

On Ubuntu, install `libxkbcommon-x11-0` for X11 keyboard support and an
appropriate Vulkan driver for your adapter. The qualification runner uses
the Mesa software Vulkan driver; that is not a hardware benchmark.

A native runner may verify CLI, architecture and checksums without having a
desktop session. The manifest specifically names whether each desktop window
was observed; absence of evidence is not a passed desktop test.

## Candidate qualification

GitHub Actions compiles locked dependencies from the exact candidate commit.
That job tests the binary **extracted from the package**, not just the build
directory: x64 magic, version, byte-exact checkpoint continuation, and
byte-exact study results under different worker counts. Linux additionally
requires a native window and a non-blank Xvfb/software Vulkan still image.
The optional Windows desktop observation is recorded separately from the
success of the Windows CLI. The build step outputs a per-platform manifest
with commit, executable hash, archive sizes and hashes, and exact test scope.
Preview artifacts are not a public release.

For a separate Windows desktop check, use the matched standalone/portable
binary and record which GPU backend initialized rather than inferring it
from CI compilation. Previous public releases and tags are not modified.

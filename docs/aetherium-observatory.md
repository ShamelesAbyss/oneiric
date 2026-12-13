# Aetherium | native habitat observatory

The waking habitat is a native WGPU surface. A WGSL pass samples a bounded
two-channel field derived from the current measured food and hazard grids.
Ultraviolet contours and teal gradients make resource structure visible over an
obsidian backdrop. The visual shimmer, speckling and glows are rendering
effects, not new simulated terrain, species, or flows. Mint marks a waking
specimen; violet means the history recorded a solo or group dream within
the last two ticks, not that the simulator assigns a continuous sleep state.

- **Drag** to pan. The mouse wheel anchors zoom to the point under the cursor.
  Double-click or use **Recenter** to restore the overview.
- Click a specimen and use **Enter dream**, **Group**, **Memories**, or **Lineage**.
  The existing shared timeline and nested layer controls show recorded state,
  not an illustration of what the system might do.
- **F9** toggles an observation-only canvas without changing the simulation.
  The original **2D Field** and **3D Orbit** remain available.
- **Low**, **Balanced**, and **High** bound each sampling axis to 48, 96 or 192,
  with at most 96, 256 or 512 agent markers. Low disables terrain spark shading.
  Coarse samples average their measured source cells. The maximum field upload
  is 144 KiB; a paused camera-only change updates a 48-byte uniform, not the field.
- **Ambient motion** can be disabled. The shader phase and graph pulse become
  static, camera easing is disabled, and a paused model stops scheduling periodic
  redraws. Input, pending worker results and simulation steps still redraw.
- The Memory Network draws at most 96 recent nodes, 480 association edges and
  72 moving highlights per update. Edges encode actual shared cues/symbols; the
  moving highlight does not claim neural or simulated memory traversal.

## Measurement scope

The HUD shows CPU time to prepare an update and p95 across the last 120 UI
updates. Update frequency is not presentation FPS. The timer does not include
GPU timestamps; do not use it to infer hardware graphics throughput. Scene
rendering does not change archive schema or simulation model identifiers.

### Native smoke and resource sample

Linux x64 development build, virtual 1600 × 1020 window, software Vulkan
(lavapipe). A real checkpoint at seed 44041, tick 48, with twelve living
agents opened in the habitat. Specimen 0 was selected directly on the surface;
the app opened its dream and memory network, showed its native observation
canvas, zoomed via wheel, then restored the instruments. The 24 × 24 world
uploaded a 2.25 KiB field packet.

With the simulation paused and camera stationary, three consecutive 3-second
process-only samples (ambient motion on, off, on) used 305%, 0%, and 350%
relative to one CPU core. RSS was about 111.5–111.6 MiB at the interval
boundaries. This is an illustrative software-renderer result with no discrete
GPU; it excludes the X server and makes no claim about hardware performance
or energy use. In the still interval no complete 10-ms CPU tick was observed,
not an assertion of zero cost at all times.

![Native Aetherium habitat with instrument panel and selected specimen](screenshots/aetherium-instruments.webp)

![Native Aetherium observation canvas after zooming](screenshots/aetherium-observation.webp)

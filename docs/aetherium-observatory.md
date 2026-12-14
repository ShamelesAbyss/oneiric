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
  with 3, 5 or 7 body segments as detail limits. All living specimens remain eligible
  for drawing; populations above 512 use reduced body detail. The selected body
  retains additional detail. Low disables terrain spark shading.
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

## Living Dreamscape observation controls

Organisms have deterministic artistic phenotypes: exploration affects segments
and sensors; risk sensitivity affects shell width; sociality affects violet
signaling points; learning rate affects the core. These are visual encodings,
not biological anatomy or new simulated capabilities. Bodies share one color mesh.
Stable-ID motion interpolates actual snapshot endpoints along the shortest toroidal
route. It does not recover unrecorded intermediate paths when several ticks arrive
in one snapshot. Newborns start at their measured location; loads/resets discard
old tracks. Pausing stops locomotor phase; Ambient motion controls decorative light.
The 2D field now aligns body coordinates to resource cells; Orbit remains available.

Habitat, Food and Hazard select real field channels. Field/organism quality does
not alter the scientific model. Current genome histograms cover living organisms;
there is no claim of an archived historical genome series. The rail scrolls at
shorter resolutions and keeps live instrument row heights fixed through RUN.

Telemetry selects population, energy, harvested food, threat events, replay nodes,
exchanges, shared sessions and participant appearances. The last six are cumulative
counts. Hover reads a retained sample and its correlated counters; no interpolation
is presented as historical evidence. Tick-zero guidance never advances the world.
Memory nodes expose original source, age, salience and reward proxy; click pins a
readout. Transferred memories have an outer provenance ring. Lineage nodes can be
selected, their retained ancestry is highlighted, and Follow parent navigates it.
Missing retired ancestors and unavailable ancestral genomes are not reconstructed.

For explicit native measurements:

```sh
oneiric observe --population 256 --width 1920 --height 1080 --quality high --active --profile-output native.json --seconds 10
python tools/profile_native.py target/release/oneiric.exe measurements
```

The ordinary launch remains paused. `observe --active` advances only its new,
disposable ecosystem. Reports record adapter identity and actual physical content
size. Requested dimensions are logical points; window manager/DPI constraints can
change actual size. UI preparation excludes GPU execution and presentation, which
are recorded as unmeasured. The Windows matrix sampler records process CPU time,
working set and private memory; it does not measure total system or GPU memory.

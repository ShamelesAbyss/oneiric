<div align="center">

<img src="docs/brand/oneiric-banner.svg" alt="ONEIRIC — The Dream Engine, a violet orbital emblem surrounding an artificial subconscious" width="100%">

# O N E I R I C

**THE DREAM ENGINE**

*An artificial universe that dreams when nobody is watching.*

![Status: Early development](https://img.shields.io/badge/status-early%20development-9B72E8?style=for-the-badge&labelColor=141020)
![Design: Rust first](https://img.shields.io/badge/design-Rust%20first-D8C8F3?style=for-the-badge&logo=rust&logoColor=white&labelColor=141020)
![Rendering target: WGPU](https://img.shields.io/badge/rendering%20target-WGPU-7255C7?style=for-the-badge&labelColor=141020)
![Discipline: Artificial life](https://img.shields.io/badge/research-artificial%20life-39285D?style=for-the-badge&labelColor=141020)

[Vision](#the-question) · [Architecture](#the-dream-cycle) · [Observatory](#the-observatory) · [Experiments](#experimental-design) · [Roadmap](#research-roadmap)

</div>

---

> **What happens when an artificial organism learns from an experience that never occurred?**

## The question

**ONEIRIC** (from Greek *oneiros*, dream) is an experimental artificial-life research project exploring synthetic dreaming, memory recombination, adaptive behavior and bounded recursive simulation.

Its premise is simple: give an artificial organism a world in which to live, a memory of what it encounters, and a second world constructed from fragments of those experiences. Then measure whether that imagined world changes how it behaves when it returns to the first.

ONEIRIC is designed as a standalone, visual research laboratory, not a chatbot, LLM wrapper, or conventional game. The initial research scope is algorithmic artificial life; external language models are not required or planned for the first implementation.

> [!NOTE]
> **Foundational phase.** This README describes the intended architecture and research agenda. At the time of its creation, the repository had no committed simulation code, verified benchmarks, screenshots or downloadable builds. Milestones will be updated as implementation and evidence land.

## The dream cycle

```mermaid
flowchart LR
    W["Waking world"] --> M["Experience memory"]
    M --> S["Sleep transition"]
    S --> D["Synthetic dream"]
    D --> C["Consolidation"]
    C --> W
    D -. "bounded recursion" .-> R["Nested dream"]
    R --> D
    classDef wake fill:#171526,stroke:#9b91d5,color:#f0eaff
    classDef dream fill:#291845,stroke:#aa79ef,color:#f0eaff
    class W,M,C wake
    class S,D,R dream
```

| Layer | Intended function |
| :--- | :--- |
| **Waking world** | Organisms perceive, move, consume resources, reproduce and encounter environmental pressures. |
| **Memory substrate** | Store experience fragments with context, salience, provenance and decay. |
| **Sleep scheduler** | Trigger bounded periods of offline synthetic experience. |
| **Dream generator** | Recombine memories into altered environments and counterfactual situations. |
| **Consolidation** | Apply explicitly defined learning rules to selected synthetic experiences. |
| **Recursion** | Permit nested dream environments within strict depth, time and memory budgets. |

The central hypothesis is that generated experiences may alter future behavior. Whether this produces an advantage, a disadvantage, or no measurable effect remains an empirical question.

## The observatory

The intended desktop interface is a research instrument: an explorable world with a visible boundary between measured simulation state and interpretation.

| Instrument | Intended visualization |
| :--- | :--- |
| **VIGIL** | Waking habitat, population dynamics, ecology and organism selection. |
| **LIMEN** | Sleep transitions, dream entry and individual dream environments. |
| **MNEMOSYNE** | Memory graphs, associative links, provenance and decay. |
| **ABYSS** | Nested dream layers with explicit recursion depth and resource counters. |
| **SPECTRUM** | Comparative experiments, lineage histories and behavioral telemetry. |

Target interaction: select a sleeping organism in the waking habitat, enter its dream, inspect the memory fragments that produced it, then track the organism's behavior after waking.

The visual direction is obsidian backgrounds, ultraviolet light, lunar-silver typography and restrained bioluminescence. Every research visualization must be backed by actual simulation data.

## Experimental design

| Hypothesis | Proposed measurement | Control |
| :--- | :--- | :--- |
| Dream rehearsal improves adaptation | Held-out task success and survival | No dreaming; matched compute |
| Recombination enables novel strategies | Behavioral diversity and transfer | Ordinary memory replay |
| Synthetic experiences can be harmful | Error rate and false-memory persistence | Provenance-aware consolidation |
| Shared dreams alter group behavior | Information diffusion and coordination | No memory exchange |
| Recursive dreams change learning | Marginal benefit versus resource cost | Depth-one dreams |

Experiments should use matched initial conditions, multiple deterministic seeds, comparable resource budgets and predeclared outcome metrics. Preserve negative results, report variability, and separate exploratory observations from confirmatory tests.

## Research roadmap

| Phase | Codename | Research objective | Status |
| :---: | :--- | :--- | :--- |
| 01 | **HYPNOS** | Seeded artificial habitat and organism lifecycle | Planned |
| 02 | **MNEMOSYNE** | Associative memory, decay and adaptive behavior | Planned |
| 03 | **MORPHEUS** | Experience-derived dream generation | Planned |
| 04 | **PHOBETOR** | Threat rehearsal and counterfactual adaptation | Planned |
| 05 | **PHANTASOS** | Shared dreams and memory exchange | Planned |
| 06 | **OUROBOROS** | Bounded recursive dreaming | Planned |
| 07 | **MYTHOS** | Recurring learned motifs and cultural transmission proxies | Planned |
| 08 | **AWAKENING** | Integrated observatory and comparative research tooling | Planned |

A milestone is complete only when its implementation, tests and reproducible evidence are available.

## Engineering direction

- **Rust-first:** modular simulation, learning, persistence and presentation layers.
- **WGPU target:** hardware-accelerated visualization with rendering decoupled from simulation time.
- **Reproducibility:** explicit seeds, versioned state, deterministic experiment modes and exportable results.
- **Resource discipline:** bounded populations, memory, recursion, work queues and GPU allocation.
- **Distribution target:** native Windows and Linux builds, CI checks and release checksums.
- **Performance target:** interactive rendering at up to 60 FPS where hardware permits; measured performance will replace targets once available.

### Build & release status

No build commands or installation instructions are published yet because an executable project has not been verified. Follow [commits](https://github.com/ShamelesAbyss/oneiric/commits/main/) and [releases](https://github.com/ShamelesAbyss/oneiric/releases) for implementation and distribution updates.

## Scientific boundaries

ONEIRIC uses words such as *dream*, *nightmare*, *memory* and *mythology* as names for operational computational mechanisms. They do not imply subjective experience, biological sleep, sentience or consciousness. Claims of emergence must be supported by controls, recorded observations and reproducible experiments rather than visual resemblance or evocative terminology.

## Identity

<div align="center">
<img src="docs/brand/oneiric-mark.svg" width="128" alt="ONEIRIC orbital dream emblem">

**THE ORBITAL ONEIROS**

*A broken orbit around a nested world: experience, sleep, imagination, return.*

</div>

The [identity guide](docs/brand/README.md) defines the palette, emblem and visual conventions for future interfaces and research figures.

---

<div align="center">

**ONEIRIC · THE DREAM ENGINE**

*Reality supplies the fragments. Imagination rearranges them. Science measures the difference.*

A project by [ShamelesAbyss](https://github.com/ShamelesAbyss).

</div>

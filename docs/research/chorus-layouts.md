# Chorus Across Three Shores

**Protocol:** `chorus-heldout-layouts-v1`. This is a controlled sensitivity experiment, not an independent replication of the original study or a test of general cooperation.

Before inspecting any new outcomes, fix the following surfaces, dose, and contrasts. Replay the same 12 reference seed blocks (first seed 44041). Within each accepted roster, execute each Chorus arm once using its original waking memories, anchor, supply and computational budget. Use exact copies of each post-dream state to run three additional eight-tick, no-regrowth probes. The new layouts cannot affect which rosters enter the study.

| Held-out context | Initial food | Hazard |
| --- | --- | --- |
| Checkerboard | One harvest quantum in each of 288 checkerboard tiles | Original seeded field |
| Food bank | The same 288 quanta concentrated in one contiguous half | Same seeded field |
| Food bank with ridge | Same contiguous food bank | Same field except the central food-side seam is set to 0.20 |

A deterministic bit derived from the original held-out world seed swaps checkerboard parity and mirrors the food-bank side for each roster; every arm gets the same bit, starting coordinates, map and tie-break keys. The checkerboard/food-bank contrast changes food layout at matched total supply. The bank/ridge contrast raises hazard on exactly one column and is not a matched total-hazard experiment. The original probe is a reference condition with a *different* food budget, and is not part of those matched between-context manipulations.

For each context, report per-seed shared-minus-partitioned, shared-minus-direct, and frozen shared-minus-frozen partitioned utility contrasts with the original exploratory paired-seed bootstrap. A nonzero frozen contrast invalidates the experiment. Report all layouts, including null and directionally inconsistent results. Treat intervals separately as exploratory; they are not multiplicity-adjusted. Do not use roster counts as independent replicate counts or infer a ranking across layouts from overlapping intervals.

```sh
cargo run --locked -- chorus-sensitivity --seed 44041 --blocks 12 --output chorus-layouts-44041.json
cargo run --locked -- audit-chorus-sensitivity --input chorus-layouts-44041.json
```

Output is bounded and refuses to replace an existing file. The archive contains the legacy-format reference plus every extra arm's probe outcome keyed by seed block and roster. Repeating the command with a new output path should reproduce byte-identical evidence for the same build and seed. No prior data or command format changes.

## Recorded run: seed 44041, 12 blocks

The isolated Linux run kept all 328 original rosters and the original 7,920 decisions per arm in each additional waking layout. The replay matched byte-for-byte at one versus four Rayon workers. The historical reference archive remained byte-identical.

| Held-out context | Shared − partitioned, exploratory 95% | Shared − direct, exploratory 95% |
| --- | ---: | ---: |
| Checkerboard | +0.000720 [−0.000521, +0.001818] | +0.000074 [−0.000560, +0.000839] |
| Food bank | +0.002209 [+0.000028, +0.004762] | +0.000213 [−0.001184, +0.001373] |
| Food bank with ridge | −0.000317 [−0.002405, +0.001598] | −0.000227 [−0.001235, +0.000740] |

All three frozen comparisons were exactly zero. Only the food bank's comparison with partitioned dreaming narrowly excluded zero in the unadjusted interval. It did not beat direct exchange, the sign did not persist with the ridge, and this experiment does not test a formal treatment-by-layout interaction. This is a lead for an independent confirmation study, not evidence of a general benefit.

- Complete layout archive: 8,496,054 bytes, SHA-256 `edb3d72d063accb80f799e69f5110308386657318a403f1fa5ab5bd99f26cebb`.
- Unchanged reference archive: SHA-256 `5a15651025e33afae99ae4568e232f3f49b5a33148e07bab13f884651031f9cb`.

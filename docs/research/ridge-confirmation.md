# Ridge Check: a fresh-seed test of the Three Shores lead

**Prespecified protocol `chorus-ridge-v1`.** The original 12-block layout study is exploratory. It suggested a benefit of shared rather than partitioned dreams in a food bank without a ridge, and no benefit after imposing a ridge. Comparing two intervals is not a test of that difference.

1. Freeze the sample at **16 seed blocks**, starting at hexadecimal `52494447455f0001` (chosen from the word RIDGE, not a seed search), using the existing Chorus seed stride. Require disjoint block identifiers from all 12 original blocks rooted at 44041. Do not substitute or add seeds after inspecting results.
2. Reuse Three Shores’ eight-tick probe, identical waking/dream exposure across each paired roster, fixed food quota, and the same food-bank/ridge worlds per arm. No simulated subject or roster counts as an independent replicate.
3. For each roster, compute **(shared − partitioned utility in the bank) − (shared − partitioned utility with the ridge)**. Average paired roster differences within each seed block. Report every seed, the equal-weight mean, and direction counts. The primary directional prediction is a positive block contrast. The only decision rule is a one-sided exact binomial sign test, at 0.05, excluding exact zeros and reporting them. It assumes independent seed blocks and tests a positive sign tendency among non-ties, not the mean effect. The relative effect could reflect changes in either arm.
4. The frozen shared/partitioned probes must coincide in both tested layouts in every roster. Descriptive contrasts in the underlying archive are not additional confirmatory tests. The intervention raises ridge hazard while holding food and placement fixed. Conclusions are limited to this simulation and protocol.

```sh
cargo run --locked -- chorus-ridge --output ridge-confirmation.json
cargo run --locked -- audit-chorus-ridge --input ridge-confirmation.json
```

The archive includes every probe and records its originating seed. Output is bounded and never overwrites an existing file. Independent replay must reproduce the canonical bytes. The original study commands and archives are unchanged.

## Recorded result

The directional prediction **did not reproduce** in the fresh cohort. Of 16 independent seed blocks (433 paired rosters), eight favored the food bank and eight favored the ridge; no ties. The equal-weight mean interaction was −0.000809, opposite the exploratory direction. The exact one-sided sign-test p was 0.598190. This does not establish equivalent layouts or prove there is no interaction; it means this held-out test does not support the predicted direction.

The Linux archive replay matched byte-for-byte at one versus four Rayon workers: 12,197,641 bytes, SHA-256 `4761ddbff353d55770f877e7450fa5f39b47d2e92187ce47d4725340dd526f91`. All frozen controls remained identical. Inspect `blocks` for each paired seed result and `underlying` for per-roster evidence, rather than selecting only the strongest layouts.

## Visual audit

![Paired food-bank and ridge results for every seed with the matched interaction on the same scale](ridge-locked-observatory.svg)

Each row shows one seed block. The connecting segment in the left panel pairs its two layout effects; the dot in the right panel shows their actual difference. The chart is generated from replay-verified evidence, uses the same quantitative scale in both panels, and contains no external resources or scripts.

```sh
cargo run --locked -- audit-chorus-ridge --input ridge-confirmation.json --svg new-ridge-chart.svg
```

The chart command refuses to overwrite an existing file and never draws data from a changed archive that fails the exact replay.

## Inspect the paired observations

```sh
cargo run --locked -- audit-chorus-ridge --input ridge-confirmation.json \
  --seed-csv ridge-seeds.csv --roster-csv ridge-rosters.csv
```

The same exact replay gates both CSVs. **Use the seed table for inference.** It contains one row per independent seed block, with the within-block shared-minus-partitioned effect in each layout and their matched difference. The roster table traces those estimates to paired utilities, harvests, contests, decision budgets and frozen-control checks. Its rows are nested within seeds and must not be counted as independent observations. Hex identifiers preserve all 64 bits; import the identifier columns as text. These exports are deterministic and never overwrite existing files.

## Verify in the native observatory

Open **Ridge Evidence…** in the desktop experiment controls, enter the local path to `ridge-confirmation.json`, and choose **Replay and verify**. A single background job replays the exact archive. It cannot write to the archive or change the live world. Only a successful audit reveals the seed-level table; editing the path clears the prior report.

The `ridge-desk-check` command exercises the same worker without opening a window. It is used by CI, not a replacement for testing the desktop layout.

You can also open the observatory directly at a local archive:

```sh
cargo run --locked -- open-ridge-desk --input ridge-confirmation.json
```

The Linux native capture check starts this actual application window and waits for its verified replay status before capturing it on an X11 screen. This checks the rendered panel, not physical GPU performance or mouse interaction. Windows CI retains the exact native worker replay test.

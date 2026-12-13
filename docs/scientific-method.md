# The Scientific Method | held-out nested dream study

This assay tests whether the programmed nested-dream update transfers to
unseen synthetic habitats better than the same number of flat continuations.
It is a common-exposure policy study, **not** an estimate of the effect of
recursive dreams in an evolving population. Historical factorial modes are
still available for ecological experiments.

## Design

A trace-storing reference run generates the training experiences. It has no
dreaming, waking exchange, or reward learning. Every 12 ticks, the enrolled
founders still present supply the same waking observations to each condition.
Agents that die stop contributing exposures, but are not dropped from the
evaluation. Each enrolled agent is probed again with its original founded
genome. The learned per-action preferences are the only data carried into
testing; no synthetic memory, reward or environmental state leaks into it.

The five arms execute the same number of decisions whenever a scene qualifies:

1. **Neutral frozen:** undistorted reconstruction, flat continuations, no update.
2. **Flat frozen:** counterfactual base and flat continuations, no update.
3. **Flat plastic:** same architecture, with bounded nested updates.
4. **Recursive frozen:** counterfactual base and nested continuation, no update.
5. **Recursive plastic:** same architecture, with bounded nested updates.

The original Morpheus decision policy does not update weights in any arm.
Nested updates alone are enabled or disabled. Every evaluated specimen sees
the same three distinct, never-trained-on test habitats within a seed block:
an unseen baseline, a hazard crosswind, and an offset resource shoal. Tests
run without further learning and report utility, resource harvested,
hazard cost and chosen actions. Evaluation uses visual terrain and the
learned action weights for its first move; it uses the ordinary stable
synthetic decision policy thereafter.

For inference, average the three returns over original founders **within each
block**. Subtract the equally weighted arm means in that block, then average
the paired differences across seeds. Paired standardized effect `d_z` is
mean difference divided by sample standard deviation of those differences
(undefined at zero dispersion). The reported interval resamples paired
seed blocks with replacement 2,000 times and takes the empirical 2.5th and
97.5th percentiles. This exploratory interval is unadjusted for the additional
contrasts; it is not a confirmatory significance test.

## Recorded result

```sh
oneiric study --seed 44041 --replicates 12 --founders 16 --training-ticks 96 \
  --nested-budget 24 --nested-depth 3 --output study.json
```

Each arm used exactly 61,440 matched training decisions and 576 held-out
probes. All 16 founders remained in the reference stream in each of these
12 blocks. The flat-plastic arm made 414 bounded updates; recursive plastic
made 478. The frozen conditions made none.

| Contrast | Mean held-out utility difference | Exploratory 95% interval | Paired d_z |
| --- | ---: | ---: | ---: |
| Recursive vs flat, plastic (primary) | +0.00102 | [−0.00019, +0.00274] | +0.381 |
| Recursive vs flat, frozen (negative control) | 0.00000 | [0.00000, 0.00000] | undefined |
| Flat plastic vs flat frozen | −0.00063 | [−0.00173, +0.00005] | −0.348 |
| Recursive plastic vs recursive frozen | +0.00040 | [−0.00026, +0.00143] | +0.234 |

**This run does not establish a benefit.** The primary interval spans zero.
The frozen controls give identical held-out behavior despite running different
room architectures. More updates are not evidence of better learning. The
result applies to this programmed loss, policy and task family, not to
biological dreaming or subjective experience.

The complete [compressed archive](research/nested-44041-study.json.gz)
retains individual probes, paired seed effects, training counts and
configuration. Runs with one and four Rayon workers reproduced identical
uncompressed archive bytes: SHA-256
`03ae3e2e8e489cb3deaa38c0c97081e3f9a9434d1d14dee26c417659a1f50c38`.
The gzip artifact SHA-256 is
`b11da4c51def955869a0ed2ba8e5ebfd897a9185fd8010ebd38ed92ace7ddc05`.

## Auditing an archive

```sh
gzip -dc docs/research/nested-44041-study.json.gz > study.json
oneiric audit-study --input study.json
oneiric audit-study --input study.json --replay
```

The first command in ONEIRIC is a read-only consistency check. It reconstructs
the seed schedule, checks work budgets and matched per-founder exposure,
verifies frozen behavior, and recomputes each recorded seed-level contrast.
A coherent but invented archive can still pass that check. The optional replay
reruns the experiment and compares canonical JSON bytes; editing the formatting
or using a different model may fail that stronger check. Neither check
establishes an effect or replaces the independent reproduction of a study.

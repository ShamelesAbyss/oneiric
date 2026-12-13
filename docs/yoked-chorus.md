# Yoked Chorus

Yoked Chorus asks a narrower question than the [Phantasos demonstration](phantasos.md):
after **one matched group experience**, do participants make different waking
decisions in an unseen habitat? It does not test online population divergence,
subjective dreaming, or general cooperation.

```sh
RAYON_NUM_THREADS=1 oneiric chorus --seed 44041 --blocks 12 --output chorus-1.json
RAYON_NUM_THREADS=4 oneiric chorus --seed 44041 --blocks 12 --output chorus-4.json
cmp chorus-1.json chorus-4.json
```

## Protocol

- A 24-founder awake-isolated reference produces actual waking observations
  and policy states. At ticks 24, 36, 48 and 60, compose the original bounded
  rosters once, without group feedback. Retain at most the first 64 sorted
  groups per snapshot. Groups without a usable waking anchor do not enter
  any arm. A seed with no eligible group is rejected rather than silently
  removed. No arm can change the later reference stream.
- Each group starts from the same participants, memories, and seed. Run
  shared habitat with consolidation, supply-matched partitioned rooms with
  consolidation, direct exchange with equally many partitioned dummy
  decisions, and corresponding frozen shared and partitioned controls.
  Assert equal group supply, waking anchor, and participant decisions; validate
  each synthetic ledger. For every direct transfer, check original source,
  trace ID, and original time in both the donor snapshot and the receiver.
- Examine the same held-out world and fixed starting positions for all five
  arms, using the real waking chooser. Probe movement and group resource
  claims for eight simultaneous steps, with keyed tie resolution. No state
  is written back to the reference; no age changes, births, learning, or
  trace writes occur during probing. Utility is per agent-decision: one
  unit per harvest, less the cell hazard and a 0.045 movement cost.
- Average paired group differences within each seed before giving each
  seed equal weight. Intervals use 2,000 deterministic bootstrap resamples
  of seed blocks and are exploratory. The two frozen controls must have
  exactly identical waking action sequences and scores, despite different
  synthetic worlds.

The shared-vs-partitioned contrast combines changes in access and peer
interaction; it does not isolate genuine cooperation. The exchange contrast
also changes which memory mechanism applies. Matched decision counts are
**not** a claim of matched wall-clock time or memory use. The study archives
unrounded results and complete frozen comparator traces so a null finding
is not silently turned into a claim of benefit.

## Recorded result: seed 44041

The [complete archive](research/chorus-44041-study.json.gz) contains **328
groups** across **12 independent seeds**, with **7,920 dream decisions and
7,920 probe decisions per arm**. All 328 candidate groups qualified; none
were omitted by the cap or missing an anchor. Direct exchange logged 980
provenance-checked transfers. Of the 328 held-out probes, 16 changed action
sequences relative to the shared frozen comparator after shared consolidation,
8 after partitioned consolidation, and 65 after direct exchange. All frozen
comparisons matched exactly. Changed actions do not imply better actions.

| Contrast | Mean paired difference | Exploratory 95% interval |
| --- | ---: | ---: |
| Shared vs partitioned consolidation | −0.000259 | [−0.000657, +0.000111] |
| Shared consolidation vs direct exchange | −0.000184 | [−0.000514, +0.000185] |
| Frozen shared vs frozen partitioned | 0.000000 | [0.000000, 0.000000] |

Neither active contrast established a benefit from shared habitats for
this probe. The negative estimates are small and their intervals include
zero; they do not establish a disadvantage, either. No general inference
about cooperation follows from these results.

Uncompressed archive SHA-256:
`5a15651025e33afae99ae4568e232f3f49b5a33148e07bab13f884651031f9cb`.
The full archive reproduced byte-for-byte on the same Linux build using
one and four Rayon workers.

## Offline observatory

```sh
gzip -dc docs/research/chorus-44041-study.json.gz > chorus.json
oneiric audit-chorus --input chorus.json --replay --svg chorus-observatory.svg
```

The read-only audit checks seed schedules, group identities, work and supply
bounds, original trace metadata, frozen outputs, and the reported statistics.
With `--replay` the simulator also reruns every treatment and compares
canonical JSON bytes. A structure check alone does not authenticate who ran a
study or prove the claimed causal mechanism.

The standalone SVG plots every paired seed effect and its exploratory interval
against the same signed axis. Probe food/contests and direct transfers are
descriptive totals, not extra independent evidence. The chart has no scripts
or external dependencies and does not overwrite an existing output.

[Open the chart generated from the published 12-seed archive](research/chorus-44041-observatory.svg).

## Probe positive control

A separate deterministic regression fixture places one agent beside a single
harvestable cell in an otherwise empty, hazard-free habitat. The unchanged
policy and its frozen twin stay put; an otherwise identical policy with an
explicit, bounded east value bias moves east first and collects one harvest.
The check uses the same waking chooser, harvest rules, and utility calculation
as the real experiment, including the movement penalty. It tests whether the
probe can register this known positive change, not whether dreaming learns it.
The fixture does not contribute data to any archived effect estimate.

# Noctilucent foundation study: registered transfer results

Protocol: `noctilucent-foundation-yoked-v1`. The protocol was committed before the full registered run. Twelve independent seed blocks, twelve founders, 96 yoked waking acquisition ticks and four independently seeded held-out worlds per founder. Learned parameters and stored memories are frozen for 64-decision non-mortal probes.

Primary outcome: mean total measured reward proxy per founder/case over 64 decisions (−0.1 per action, +1 per harvested resource event, −1 per threat encounter). Effects are paired within independent seed blocks. The five intervals are pointwise 4,096-resample seed-block bootstrap intervals, without multiplicity adjustment.

| Prespecified contrast | Mean effect | 95% interval |
| --- | ---: | --- |
| hierarchical memory / global | -0.062500 | [-0.131944, +0.019097] |
| contextual / legacy memory | +0.015625 | [-0.036458, +0.072917] |
| hierarchical memory / contextual | -0.067708 | [-0.156250, +0.022569] |
| contextual learning / frozen | +0.036458 | [-0.046875, +0.109375] |
| true location / displaced query | -0.026042 | [-0.086806, +0.022569] |

All five intervals include zero. The experiment does not establish a held-out benefit from hierarchical retrieval or contextual learning in this setting. Differences are small relative to a 64-decision outcome. Frozen-parameter and displaced-query controls do not establish a positive learning or spatial-transfer advantage either.

This is a limited off-policy transfer test with an existing reactive food/hazard prior and independently seeded held-out maps. It is not an online survival, persistent-location, adaptive sleep, branching planning or collective cognition test. It neither establishes general intelligence nor rules out effects under a separately registered different task. No configuration was tuned after these outcomes.

Both policies have the same nominal 32-observation retrieval cap and 64 evaluation decisions. Additional trace recording copies, graph metadata and controller storage are real overhead. CPU instruction counts and resident bytes are not matched. Acquisition is yoked, not an intervention-dependent online training trajectory.

Full source-record provenance is retained in cognitive checkpoints. The study archive contains the exact model/configurations, independent seeds, all 576 founder/case probes with their arena seeds and six-arm outcomes, block means and contrasts. Exact deterministic regeneration is required by `audit-cognitive-study`.

Archive SHA-256: `fa92be41c03c7fbe07467241eaf6cab4f18cf5ac0ac087a9dbf7b8d045d70e53`.

[Registered protocol](noctilucent-protocol.md) · [Complete reproducible evidence](noctilucent-foundation.json)

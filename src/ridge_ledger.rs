//! Audited CSV for both the independent seed blocks and paired roster diagnostics.
use crate::chorus_ridge::Archive;
use std::fmt::Write;

pub(crate) fn seeds(archive: &Archive) -> String {
    let mut csv = String::from(
        "seed_hex,paired_rosters,bank_shared_minus_partitioned,ridge_shared_minus_partitioned,bank_minus_ridge\n",
    );
    for b in &archive.blocks {
        let _ = writeln!(
            csv,
            "0x{:016x},{},{},{},{}",
            b.seed,
            b.paired_rosters,
            b.bank_shared_minus_partitioned,
            b.ridge_shared_minus_partitioned,
            b.bank_minus_ridge
        );
    }
    csv
}

pub(crate) fn rosters(archive: &Archive) -> String {
    // All fields are validated numbers or our own fixed labels. No untrusted
    // text, CSV formulas, rounded IDs or implicit aggregation.
    let mut csv = String::from(concat!(
        "seed_hex,roster_hex,heldout_seed_hex,waking_tick,participants,dream_decisions_per_arm,",
        "bank_shared_utility,bank_partitioned_utility,ridge_shared_utility,ridge_partitioned_utility,",
        "bank_shared_harvest,bank_partitioned_harvest,ridge_shared_harvest,ridge_partitioned_harvest,",
        "bank_shared_contests,bank_partitioned_contests,ridge_shared_contests,ridge_partitioned_contests,",
        "bank_minus_ridge,bank_frozen_matched,ridge_frozen_matched\n"
    ));
    for (block, all) in archive
        .underlying
        .reference
        .blocks
        .iter()
        .zip(&archive.underlying.layout_probes_by_block)
    {
        for g in &block.groups {
            // The exact replay has already checked each group and its matched controls.
            let p = &all[&g.id];
            let (b0, b1, r0, r1) = (&p[0][1], &p[1][1], &p[0][2], &p[1][2]);
            let difference = (b0.net_resource_utility - b1.net_resource_utility)
                - (r0.net_resource_utility - r1.net_resource_utility);
            let _ = writeln!(
                csv,
                "0x{:016x},0x{:016x},0x{:016x},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                block.seed,
                g.id,
                g.heldout_seed,
                g.tick,
                g.members.len(),
                g.trial[0].dream_decisions,
                b0.net_resource_utility,
                b1.net_resource_utility,
                r0.net_resource_utility,
                r1.net_resource_utility,
                b0.food_collected,
                b1.food_collected,
                r0.food_collected,
                r1.food_collected,
                b0.simultaneous_contests,
                b1.simultaneous_contests,
                r0.simultaneous_contests,
                r1.simultaneous_contests,
                difference,
                p[3][1] == p[4][1],
                p[3][2] == p[4][2],
            );
        }
    }
    csv
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn csv_preserves_complete_pairing_and_recovers_seed_estimands() {
        let source = crate::chorus_ridge::run().unwrap();
        let bytes = serde_json::to_vec_pretty(&source).unwrap();
        let verified = crate::chorus_ridge::audit(&bytes).unwrap();
        let seed_csv = verified.seed_csv();
        let roster_csv = verified.roster_csv();
        assert_eq!(seed_csv.lines().count(), 17);
        assert_eq!(roster_csv.lines().count(), 434);
        let mut by_seed: BTreeMap<&str, (usize, f64)> = BTreeMap::new();
        for row in roster_csv.lines().skip(1) {
            let p: Vec<_> = row.split(',').collect();
            assert_eq!(p.len(), 21);
            assert!(
                p[..3]
                    .iter()
                    .all(|id| id.len() == 18 && id.starts_with("0x"))
            );
            assert_eq!((p[19], p[20]), ("true", "true"));
            let group = by_seed.entry(p[0]).or_default();
            group.0 += 1;
            group.1 += p[18].parse::<f64>().unwrap();
        }
        for row in seed_csv.lines().skip(1) {
            let p: Vec<_> = row.split(',').collect();
            let (n, sum) = by_seed[p[0]];
            assert_eq!(n, p[1].parse::<usize>().unwrap());
            assert_eq!(sum / n as f64, p[4].parse::<f64>().unwrap());
        }
        let mut tampered = source;
        tampered.ties = 1;
        assert!(
            crate::chorus_ridge::audit(&serde_json::to_vec_pretty(&tampered).unwrap()).is_err()
        );
    }
}

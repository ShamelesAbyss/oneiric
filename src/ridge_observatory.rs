//! Audited, script-free rendering of measured per-seed ridge contrasts.
use crate::chorus_ridge::Archive;
use std::fmt::Write;

pub(crate) fn svg(archive: &Archive) -> String {
    let height = 260 + archive.blocks.len() * 30;
    let bottom = 145 + archive.blocks.len() * 30;
    let bound = archive
        .blocks
        .iter()
        .flat_map(|row| {
            [
                row.bank_shared_minus_partitioned.abs(),
                row.ridge_shared_minus_partitioned.abs(),
                row.bank_minus_ridge.abs(),
            ]
        })
        .fold(0.0_f64, f64::max)
        .max(0.001);
    let scale = (bound * 1000.0).ceil() / 1000.0;
    let x = |v: f64, center: f64| center + 151.0 * v / scale;
    let mut out = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1080 {height}" role="img" aria-labelledby="title desc">
<title id="title">Ridge Check — paired outcomes by fresh seed</title>
<desc id="desc">Two panels show shared-minus-partitioned utility by layout and the paired bank-minus-ridge interaction for each fresh seed. {} positive, {} negative, {} ties.</desc>
<rect width="1080" height="{height}" rx="19" fill="#160f22"/>
<g font-family="sans-serif" fill="#f8efff">
<text x="30" y="43" font-size="28" font-weight="700">Ridge Check</text>
<text x="30" y="73" font-size="15" fill="#d8c9e9">The food-bank effect did not replicate in the predicted direction across {} fresh seed blocks.</text>
<text x="30" y="116" font-size="14" font-weight="700">Seed (hex)</text>
<text x="251" y="116" font-size="16" font-weight="700">Shared minus partitioned</text>
<text x="683" y="116" font-size="16" font-weight="700">Bank minus ridge interaction</text>
<circle cx="251" cy="139" r="4" fill="#f8bc87"/><text x="261" y="143" font-size="13">Food bank</text>
<rect x="367" y="135" width="8" height="8" fill="#88deef"/><text x="380" y="143" font-size="13">Food bank with ridge</text>
<text x="683" y="143" font-size="13" fill="#d8c9e9">Positive = more favorable without ridge</text>
"##,
        archive.positive,
        archive.negative,
        archive.ties,
        archive.blocks.len()
    );
    for (i, row) in archive.blocks.iter().enumerate() {
        let y = 167 + i * 30;
        let bg = if i % 2 == 0 { "#241833" } else { "#1c142a" };
        let _ = writeln!(
            out,
            r##"<rect x="21" y="{}" width="1037" height="29" rx="4" fill="{bg}"/><text x="30" y="{}" font-size="13" font-family="monospace">{:016x}</text>"##,
            y - 14,
            y + 4,
            row.seed
        );
    }
    for center in [411.0, 840.0] {
        let _ = writeln!(
            out,
            r##"<line x1="{center}" x2="{center}" y1="152" y2="{}" stroke="#af9bbf" stroke-width="1" stroke-dasharray="4 4"/>"##,
            bottom + 10
        );
        for value in [-scale, 0.0, scale] {
            let position = x(value, center);
            let label = if value == 0.0 {
                "0".to_owned()
            } else {
                format!("{value:+.3}")
            };
            let _ = writeln!(
                out,
                r##"<text x="{position:.1}" y="{}" text-anchor="middle" font-size="12" fill="#d8c9e9">{label}</text>"##,
                bottom + 26
            );
        }
    }
    for (i, row) in archive.blocks.iter().enumerate() {
        let y = 167 + i * 30;
        let bank = x(row.bank_shared_minus_partitioned, 411.0);
        let ridge = x(row.ridge_shared_minus_partitioned, 411.0);
        let effect = x(row.bank_minus_ridge, 840.0);
        let _ = writeln!(
            out,
            r##"<g data-seed="{:016x}"><title>Seed {:016x}; {} paired rosters; food bank {:+.6}; ridge {:+.6}; interaction {:+.6}</title>
<line x1="{bank:.2}" y1="{y}" x2="{ridge:.2}" y2="{y}" stroke="#9787ac" stroke-width="2"/>
<circle cx="{bank:.2}" cy="{y}" r="5" fill="#f8bc87"/>
<rect x="{:.2}" y="{}" width="9" height="9" fill="#88deef"/>
<line x1="840" y1="{y}" x2="{effect:.2}" y2="{y}" stroke="#bd9ef9" stroke-width="2"/>
<circle cx="{effect:.2}" cy="{y}" r="5" fill="#dfc7ff"/></g>"##,
            row.seed,
            row.seed,
            row.paired_rosters,
            row.bank_shared_minus_partitioned,
            row.ridge_shared_minus_partitioned,
            row.bank_minus_ridge,
            ridge - 4.5,
            y - 4
        );
    }
    let _ = writeln!(
        out,
        r##"<text x="30" y="{}" font-size="15" font-weight="700">{} positive / {} negative / {} ties · mean {:+.6} · one-sided exact sign p = {:.6}</text>
<text x="30" y="{}" font-size="13" fill="#d8c9e9">Same scale in both panels. Each row is one seed block; rosters are paired, not independent replicates.</text>
<text x="30" y="{}" font-size="13" fill="#d8c9e9">A lack of directional support is not evidence of equivalence.</text></g></svg>"##,
        bottom + 47,
        archive.positive,
        archive.negative,
        archive.ties,
        archive.mean_bank_minus_ridge,
        archive.one_sided_exact_sign_p,
        bottom + 66,
        bottom + 84
    );
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn chart_contains_all_seeds_and_reports_the_canonical_result() {
        let archive = crate::chorus_ridge::run().unwrap();
        let bytes = serde_json::to_vec_pretty(&archive).unwrap();
        let chart = crate::chorus_ridge::replay_svg(&bytes).unwrap();
        assert_eq!(chart.matches("data-seed=").count(), 16);
        assert!(chart.contains("8 positive / 8 negative / 0 ties"));
        assert!(chart.contains("0.598190") && chart.contains("not evidence of equivalence"));
        assert!(!chart.contains("<script"));
        let mut changed = archive;
        changed.positive = 16;
        assert!(
            crate::chorus_ridge::replay_svg(&serde_json::to_vec_pretty(&changed).unwrap()).is_err()
        );
    }
}

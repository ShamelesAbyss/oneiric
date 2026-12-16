//! Whole-engine timing, excluding serialization. Repeatable inputs; timing is not model state.
use oneiric::{
    model::{FACTORIAL_ARMS, RunConfig},
    sim::Simulation,
};
use std::time::Instant;

fn main() {
    println!("threads,founders,seed,ticks,living,elapsed_us,state_hash");
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        for population in [64, 256, 512] {
            for seed in [44_041, 44_042, 44_043] {
                pool.install(|| {
                    let mut sim = Simulation::new(
                        RunConfig {
                            population,
                            seed,
                            ..Default::default()
                        },
                        FACTORIAL_ARMS[7],
                    )
                    .unwrap();
                    let start = Instant::now();
                    for _ in 0..1_000 {
                        sim.step();
                    }
                    let elapsed = start.elapsed().as_micros();
                    let bytes = serde_json::to_vec(&sim).unwrap();
                    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
                    });
                    let baseline =
                        include_str!("../docs/performance/noctilucent-v060-baseline.csv");
                    let key = format!("{threads},{population},{seed},1000,");
                    let expected = baseline
                        .lines()
                        .find(|line| line.starts_with(&key))
                        .expect("registered legacy baseline")
                        .split(',')
                        .next_back()
                        .expect("fingerprint");
                    assert_eq!(
                        format!("{hash:016x}"),
                        expected,
                        "legacy serialized state changed"
                    );
                    println!(
                        "{threads},{population},{seed},1000,{},{elapsed},{hash:016x}",
                        sim.population.len()
                    );
                });
            }
        }
    }
}

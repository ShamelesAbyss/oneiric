use oneiric::model::{FACTORIAL_ARMS, RunConfig};
use oneiric::sim::Simulation;
use std::time::Instant;

fn main() {
    let seeds = [44_041u64, 44_042, 44_043, 44_044];
    println!(
        "ONEIRIC reproducibility benchmark · model={} · rng={}",
        oneiric::MODEL_VERSION,
        oneiric::RNG_VERSION
    );
    println!(
        "seed,ticks,initial_population,final_population,deterministic_work,state_fingerprint,elapsed_us"
    );
    for seed in seeds {
        let config = RunConfig {
            seed,
            ticks: 1_000,
            population: 64,
            ..Default::default()
        };
        let start = Instant::now();
        let mut sim = Simulation::new(config.clone(), FACTORIAL_ARMS[7]).expect("benchmark config");
        for _ in 0..config.ticks {
            sim.step();
        }
        let elapsed = start.elapsed().as_micros();
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for org in &sim.population {
            for value in [
                org.id,
                org.x as u64,
                org.y as u64,
                org.energy.to_bits() as u64,
            ] {
                hash ^= value;
                hash = hash.wrapping_mul(0x100_0000_01b3);
            }
        }
        let work = sim.tick * sim.initial_population as u64
            + sim.stats.dream_nodes
            + sim.stats.exchange_copies;
        println!(
            "{seed},{},{},{},{work},{hash:016x},{elapsed}",
            config.ticks,
            config.population,
            sim.population.len()
        );
    }
}

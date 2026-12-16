//! CPU wall time and serialized state size; neither is GPU timing nor resident memory.
use oneiric::{
    model::RunConfig,
    noctilucent::{Config, Controller, Lab, MemoryMode},
};
use std::time::Instant;
fn main() {
    println!("threads,founders,mode,ticks,living,wall_us,serialized_bytes,state_hash");
    for threads in [1, 4] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .unwrap();
        for population in [64, 256, 512] {
            for enabled in [false, true] {
                pool.install(|| {
                    let cfg = if enabled {
                        Config::default()
                    } else {
                        Config {
                            memory: MemoryMode::Legacy,
                            controller: Controller::Global,
                            ..Default::default()
                        }
                    };
                    let mut lab = Lab::new(
                        RunConfig {
                            seed: 44041,
                            population,
                            ..Default::default()
                        },
                        cfg,
                    )
                    .unwrap();
                    let start = Instant::now();
                    for _ in 0..100 {
                        lab.step();
                    }
                    let us = start.elapsed().as_micros();
                    lab.validate().unwrap();
                    let bytes = serde_json::to_vec(&lab).unwrap();
                    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
                        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
                    });
                    println!(
                        "{threads},{population},{},100,{},{us},{},{hash:016x}",
                        if enabled {
                            "hierarchical-contextual"
                        } else {
                            "legacy-wrapper"
                        },
                        lab.core.population.len(),
                        bytes.len()
                    );
                });
            }
        }
    }
}

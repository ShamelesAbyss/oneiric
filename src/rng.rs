use serde::{Deserialize, Serialize};

/// Small, explicit, versioned PRNG. Each simulation decision receives its own keyed stream,
/// so Rayon scheduling and thread count cannot change the random numbers an organism sees.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DetRng {
    state: u64,
}

impl DetRng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        mix64(self.state)
    }

    /// Uniform fraction in [0, 1). Uses the high 24 bits for reproducible f32 values.
    pub fn unit_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            (self.next_u64() % len as u64) as usize
        }
    }
}

/// Derive a stream from an experiment seed and stable semantic coordinates.
pub fn keyed_seed(master: u64, tick: u64, entity: u64, channel: u64) -> u64 {
    mix64(
        master
            ^ mix64(tick.wrapping_add(0xD1B5_4A32_D192_ED03))
            ^ mix64(entity.wrapping_add(0x94D0_49BB_1331_11EB))
            ^ mix64(channel.wrapping_add(0x8538_EC4D_4212_33A5)),
    )
}

pub fn mix64(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_are_repeatable_and_keyed() {
        let mut a = DetRng::new(keyed_seed(17, 4, 9, 2));
        let mut b = DetRng::new(keyed_seed(17, 4, 9, 2));
        let c = keyed_seed(17, 4, 9, 3);
        assert_eq!(a.next_u64(), b.next_u64());
        assert_ne!(keyed_seed(17, 4, 9, 2), c);
    }
}

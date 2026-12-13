use crate::rng::{DetRng, keyed_seed};
use anyhow::ensure;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct World {
    pub width: u16,
    pub height: u16,
    /// Resource quantity per tile in [0, 1].
    pub food: Vec<f32>,
    /// Stable hazard intensity per tile in [0, 0.2].
    pub hazard: Vec<f32>,
    pub seed: u64,
}

impl World {
    pub fn new(width: u16, height: u16, seed: u64) -> anyhow::Result<Self> {
        ensure!(width > 0 && height > 0, "world dimensions must be nonzero");
        let size = width as usize * height as usize;
        let mut food = Vec::with_capacity(size);
        let mut hazard = Vec::with_capacity(size);
        for i in 0..size {
            let mut rng = DetRng::new(keyed_seed(seed, 0, i as u64, 0x0057_4F52_4C44));
            food.push(0.2 + rng.unit_f32() * 0.8);
            hazard.push(rng.unit_f32() * 0.2);
        }
        Ok(Self {
            width,
            height,
            food,
            hazard,
            seed,
        })
    }

    #[inline]
    pub fn index(&self, x: u16, y: u16) -> usize {
        (y as usize % self.height as usize) * self.width as usize + x as usize % self.width as usize
    }

    #[inline]
    pub fn food_at(&self, x: u16, y: u16) -> f32 {
        self.food[self.index(x, y)]
    }

    #[inline]
    pub fn hazard_at(&self, x: u16, y: u16) -> f32 {
        self.hazard[self.index(x, y)]
    }

    pub fn regrow(&mut self, tick: u64) {
        for (i, amount) in self.food.iter_mut().enumerate() {
            let mut rng = DetRng::new(keyed_seed(self.seed, tick, i as u64, 0x4752_4F57));
            if rng.unit_f32() < 0.055 {
                *amount = (*amount + 0.12 + rng.unit_f32() * 0.12).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn world_generation_and_wrap_are_deterministic() {
        let a = World::new(7, 5, 83).unwrap();
        let b = World::new(7, 5, 83).unwrap();
        assert_eq!(a.food, b.food);
        assert_eq!(a.hazard, b.hazard);
        assert_eq!(a.index(7, 0), a.index(0, 0));
        assert_eq!(a.index(0, 5), a.index(0, 0));
    }
}

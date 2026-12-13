use crate::experiment::ArmResult;
use crate::sim::Simulation;

/// Create a standalone population-history plot from the archived, actually observed telemetry.
pub fn population_svg(arms: &[ArmResult], width: u32, height: u32) -> String {
    let width = width.max(640);
    let height = height.max(360);
    let left = 72.0;
    let right = width as f32 - 28.0;
    let top = 42.0;
    let bottom = height as f32 - 55.0;
    let max_pop = arms
        .iter()
        .flat_map(|a| a.telemetry.iter().map(|p| p.population))
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let max_tick = arms
        .iter()
        .flat_map(|a| a.telemetry.iter().map(|p| p.tick))
        .max()
        .unwrap_or(1)
        .max(1) as f32;
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect width="100%" height="100%" fill="#080910"/><text x="{left}" y="26" fill="#f0edff" font-family="sans-serif" font-size="17" font-weight="600">ONEIRIC · population trajectory (observed)</text>"##
    );
    for n in 0..=4 {
        let y = bottom - (bottom - top) * n as f32 / 4.0;
        let value = max_pop * n as f32 / 4.0;
        s.push_str(&format!(r##"<path d="M {left:.1} {y:.1} H {right:.1}" stroke="#242637" stroke-width="1"/><text x="{}" y="{:.1}" fill="#918fa7" font-size="11" text-anchor="end" font-family="monospace">{value:.0}</text>"##, left - 10.0, y + 4.0));
    }
    s.push_str(&format!(r##"<path d="M {left:.1} {top:.1} V {bottom:.1} H {right:.1}" fill="none" stroke="#57566a"/><text x="{}" y="{}" fill="#9996ad" font-family="sans-serif" font-size="12">simulation tick</text><text x="18" y="{}" transform="rotate(-90 18 {})" fill="#9996ad" font-family="sans-serif" font-size="12">living organisms</text>"##,
        (left + right) / 2.0, height as f32 - 15.0, (top + bottom) / 2.0, (top + bottom) / 2.0));
    for (idx, arm) in arms.iter().enumerate() {
        if arm.telemetry.is_empty() {
            continue;
        }
        let color = palette(idx);
        let points = arm
            .telemetry
            .iter()
            .map(|p| {
                let x = left + (right - left) * (p.tick as f32 / max_tick);
                let y = bottom - (bottom - top) * (p.population as f32 / max_pop);
                format!("{x:.1},{y:.1}")
            })
            .collect::<Vec<_>>()
            .join(" ");
        s.push_str(&format!(r##"<polyline points="{points}" fill="none" stroke="{color}" stroke-width="2" stroke-linejoin="round" opacity="0.9"/><text x="{}" y="{}" fill="{color}" font-family="monospace" font-size="10">{}</text>"##,
            left + 8.0, top + 16.0 + idx as f32 * 15.0, arm.code));
    }
    s.push_str("</svg>");
    s
}

fn palette(i: usize) -> &'static str {
    [
        "#7767ff", "#9b8dff", "#dd5cff", "#f08cf0", "#38c7ff", "#6be7df", "#ffb85c", "#e8f0ff",
    ][i % 8]
}

/// Count only draw-eligible records; caps visual instance work without mutating simulation state.
pub fn render_budget(sim: &Simulation, max_instances: usize) -> (usize, usize) {
    render_counts(&sim.world, sim.population.len(), max_instances)
}

pub(crate) fn render_counts(
    world: &crate::world::World,
    population: usize,
    max_instances: usize,
) -> (usize, usize) {
    let total = population
        + world.food.len()
        + world
            .food
            .iter()
            .map(|&food| food_particle_count(food))
            .sum::<usize>();
    (total.min(max_instances), total)
}

/// Number of deterministic visual flecks attributable to a tile's actual food quantity.
/// These are renderer samples, not additional simulated organisms or resource units.
pub fn food_particle_count(food: f32) -> usize {
    if food <= 0.35 {
        0
    } else {
        (((food.clamp(0.0, 1.0) - 0.35) * 5.0).ceil() as usize).min(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn food_flecks_are_zero_below_threshold_and_hard_capped() {
        assert_eq!(food_particle_count(0.0), 0);
        assert_eq!(food_particle_count(0.35), 0);
        assert_eq!(food_particle_count(0.36), 1);
        assert_eq!(food_particle_count(0.8), 3);
        assert_eq!(food_particle_count(1.0), 3);
        assert_eq!(food_particle_count(2.0), 3);
    }
}

//! Read-only visual phenotypes and snapshot interpolation. Never serialized or fed to policy.
use crate::model::{Genome, Organism};
use eframe::egui::{
    self, Color32, Pos2, Vec2,
    epaint::{Mesh, Vertex},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    pub position: Vec2,
    pub heading: f32,
    pub stride: f32,
}

struct Track {
    from: Vec2,
    to: Vec2,
    heading: f32,
    target_heading: f32,
    elapsed: f32,
    duration: f32,
    stride: f32,
}

#[derive(Default)]
pub(crate) struct Motion {
    tracks: BTreeMap<u64, Track>,
}

fn wrapped_delta(from: Vec2, to: Vec2, span: Vec2) -> Vec2 {
    let d = to - from;
    Vec2::new(
        (d.x + span.x * 0.5).rem_euclid(span.x) - span.x * 0.5,
        (d.y + span.y * 0.5).rem_euclid(span.y) - span.y * 0.5,
    )
}

fn position(t: &Track) -> Vec2 {
    let a = (t.elapsed / t.duration).clamp(0.0, 1.0);
    t.from + (t.to - t.from) * (a * a * (3.0 - 2.0 * a))
}

impl Motion {
    pub fn sync(&mut self, population: &[Organism], span: Vec2, duration: f32, reset: bool) {
        if reset {
            self.tracks.clear();
        }
        // Population IDs are stable; no trajectory is fabricated for a newborn or loaded world.
        let living: std::collections::BTreeSet<_> = population.iter().map(|o| o.id).collect();
        self.tracks.retain(|id, _| living.contains(id));
        for o in population {
            let p = Vec2::new(f32::from(o.x) + 0.5, f32::from(o.y) + 0.5);
            if let Some(t) = self.tracks.get_mut(&o.id) {
                let current = position(t);
                let delta = wrapped_delta(current, p, span);
                t.from = current;
                t.to = current + delta;
                t.elapsed = 0.0;
                t.duration = duration.clamp(0.016, 1.0);
                if delta.length_sq() > 0.0001 {
                    t.target_heading = delta.y.atan2(delta.x);
                }
            } else {
                let heading = match o.last_action {
                    1 => -std::f32::consts::FRAC_PI_2,
                    3 => std::f32::consts::FRAC_PI_2,
                    4 => std::f32::consts::PI,
                    _ => 0.0,
                };
                self.tracks.insert(
                    o.id,
                    Track {
                        from: p,
                        to: p,
                        heading,
                        target_heading: heading,
                        elapsed: 1.0,
                        duration: 1.0,
                        stride: 0.0,
                    },
                );
            }
        }
    }

    pub fn advance(&mut self, dt: f32, running: bool) {
        for t in self.tracks.values_mut() {
            if running {
                let before = position(t);
                t.elapsed = (t.elapsed + dt).min(t.duration);
                t.stride += (position(t) - before).length() * 5.0;
                let turn = (t.target_heading - t.heading + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                t.heading += turn * (1.0 - (-dt * 16.0).exp());
            } else {
                t.elapsed = t.duration;
                t.heading = t.target_heading;
            }
        }
    }

    pub fn pose(&self, o: &Organism, span: Vec2) -> Pose {
        self.tracks.get(&o.id).map_or(
            Pose {
                position: Vec2::new(f32::from(o.x) + 0.5, f32::from(o.y) + 0.5),
                heading: 0.0,
                stride: 0.0,
            },
            |t| {
                let p = position(t);
                Pose {
                    position: Vec2::new(p.x.rem_euclid(span.x), p.y.rem_euclid(span.y)),
                    heading: t.heading,
                    stride: t.stride,
                }
            },
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Phenotype {
    pub segments: usize,
    pub armor: f32,
    pub antenna: f32,
    pub signal: f32,
    pub learning: f32,
}

impl Phenotype {
    pub fn new(g: Genome) -> Self {
        Self {
            segments: 3 + (g.exploration.clamp(0.0, 1.0) * 4.0) as usize,
            armor: g.risk_sensitivity.clamp(0.0, 1.0),
            antenna: 0.5 + g.exploration.clamp(0.0, 1.0) * 1.8,
            signal: g.sociality.clamp(0.0, 1.0),
            learning: g.learning_rate.clamp(0.0, 1.0),
        }
    }
}

fn ellipse(mesh: &mut Mesh, center: Pos2, along: Vec2, across: Vec2, color: Color32, sides: u32) {
    let start = mesh.vertices.len() as u32;
    mesh.vertices.push(Vertex {
        pos: center,
        uv: egui::epaint::WHITE_UV,
        color,
    });
    for i in 0..sides {
        let a = i as f32 * std::f32::consts::TAU / sides as f32;
        mesh.vertices.push(Vertex {
            pos: center + along * a.cos() + across * a.sin(),
            uv: egui::epaint::WHITE_UV,
            color,
        });
        mesh.indices
            .extend_from_slice(&[start, start + 1 + i, start + 1 + (i + 1) % sides]);
    }
}

fn limb(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, color: Color32) {
    let d = b - a;
    let normal = Vec2::new(-d.y, d.x).normalized() * width * 0.5;
    let start = mesh.vertices.len() as u32;
    for pos in [a + normal, a - normal, b - normal, b + normal] {
        mesh.vertices.push(Vertex {
            pos,
            uv: egui::epaint::WHITE_UV,
            color,
        });
    }
    mesh.indices
        .extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
}

/// Append all anatomy into a single color mesh. Traits are artistic encodings, not anatomy claims.
pub(crate) struct Style {
    pub size: f32,
    pub detail: usize,
    pub color: Color32,
    pub ambient: f32,
}

pub(crate) fn append(mesh: &mut Mesh, o: &Organism, point: Pos2, pose: Pose, style: Style) {
    let Style {
        size,
        detail,
        color,
        ambient,
    } = style;
    let p = Phenotype::new(o.genome);
    let f = Vec2::angled(pose.heading);
    let n = Vec2::new(-f.y, f.x);
    let count = p.segments.min(detail.max(2));
    let radius = size * (0.38 + p.armor * 0.17);
    // One restrained halo per body, included in the same mesh as its anatomy.
    ellipse(
        mesh,
        point,
        f * size * 1.5,
        n * size * 1.15,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 14),
        12,
    );
    for i in (0..count).rev() {
        let t = i as f32 / (count - 1) as f32;
        let bend = (pose.stride - t * 3.0).sin() * size * 0.10 * t;
        let c = point - f * ((t - 0.32) * size * 1.9) + n * bend;
        let r = radius * (1.0 - t * 0.55);
        if detail >= 4 {
            for side in [-1.0, 1.0] {
                let root = c + n * side * r * 0.6;
                let tip = c - f * r * 0.65
                    + n * side * r * (1.65 + (pose.stride + i as f32).sin() * 0.20);
                limb(mesh, root, tip, 0.85, color.gamma_multiply(0.65));
            }
        }
        ellipse(
            mesh,
            c,
            f * r * 1.25,
            n * r,
            Color32::from_rgb(18, 58, 69),
            10,
        );
        ellipse(
            mesh,
            c - f * r * 0.12,
            f * r * 0.88,
            n * r * 0.68,
            color.gamma_multiply(0.60 + 0.25 * (1.0 - t)),
            10,
        );
        if p.signal > 0.4 && detail >= 4 {
            ellipse(
                mesh,
                c + n * r * 0.42,
                f * 0.7,
                n * 0.7,
                Color32::from_rgb(191, 162, 255),
                6,
            );
        }
    }
    let head = point + f * size * 0.8;
    for side in [-1.0, 1.0] {
        let tip = head + f * size * p.antenna * 0.65 + n * side * size * 0.5;
        limb(
            mesh,
            head + n * side * radius * 0.35,
            tip,
            0.8,
            color.gamma_multiply(0.8),
        );
        if detail >= 4 {
            ellipse(mesh, tip, f * 1.0, n * 1.0, color, 6);
        }
    }
    let pulse = 0.85 + (ambient + (o.id % 31) as f32).sin() * 0.15;
    ellipse(
        mesh,
        head - f * size * 0.18,
        f * (0.8 + p.learning * 1.6),
        n * 1.0,
        Color32::from_rgb((210.0 * pulse) as u8, 250, 244),
        8,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        model::{FACTORIAL_ARMS, RunConfig},
        sim::Simulation,
    };
    #[test]
    fn wrap_pause_reset_and_read_only_rendering() {
        let sim = Simulation::new(RunConfig::default(), FACTORIAL_ARMS[7]).unwrap();
        let bytes = serde_json::to_vec(&sim).unwrap();
        let mut o = sim.population[0].clone();
        let span = Vec2::splat(48.0);
        let mut motion = Motion::default();
        o.x = 47;
        o.y = 10;
        motion.sync(&[o.clone()], span, 0.2, false);
        o.x = 0;
        motion.sync(&[o.clone()], span, 0.2, false);
        motion.advance(0.1, true);
        let midway = motion.pose(&o, span);
        assert!(midway.position.x < 0.01 || midway.position.x > 47.99);
        motion.advance(0.1, false);
        let paused = motion.pose(&o, span);
        motion.advance(10.0, false);
        assert_eq!(paused.stride, motion.pose(&o, span).stride);
        assert_eq!(paused.position, Vec2::new(0.5, 10.5));
        o.x = 20;
        motion.sync(&[o.clone()], span, 0.2, true);
        assert_eq!(motion.pose(&o, span).position.x, 20.5);
        let phenotype = Phenotype::new(o.genome);
        assert_eq!(phenotype, Phenotype::new(o.genome));
        let mut mesh = Mesh::default();
        append(
            &mut mesh,
            &o,
            Pos2::ZERO,
            midway,
            Style {
                size: 6.0,
                detail: 7,
                color: Color32::WHITE,
                ambient: 0.0,
            },
        );
        assert!(mesh.is_valid());
        assert_eq!(bytes, serde_json::to_vec(&sim).unwrap());
    }
}

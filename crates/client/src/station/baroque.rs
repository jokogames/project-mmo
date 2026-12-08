//! The station's style: a baroque space opera. Marbles white, black, red and green, gold and
//! bronze, crimson velvet and damask, lapis, dark polished woods; candles, oculi and stained glass
//! for its lights. The paints, and the ornaments built of them: urns with their trees, gilded
//! benches, domed kiosks, an armillary sphere, chandeliers, statues.
//!
//! Every ornament is drawn in metres into a voxel [`Grid`].

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::voxel::{Finish, Grid, Voxel, hash};

/// The paints of a grid, by name.
#[derive(Clone, Copy)]
pub struct Paints {
    pub marble: Voxel,
    pub vein: Voxel,
    pub black: Voxel,
    pub rosso: Voxel,
    pub verde: Voxel,
    pub ivory: Voxel,
    pub gold: Voxel,
    pub old_gold: Voxel,
    pub bronze: Voxel,
    pub velvet: Voxel,
    pub damask: Voxel,
    pub thread: Voxel,
    pub wood: Voxel,
    pub wood2: Voxel,
    pub ebony: Voxel,
    pub lapis: Voxel,
    pub stone: Voxel,
    pub stone2: Voxel,
    pub joint: Voxel,
    pub linen: Voxel,
    pub leaf: Voxel,
    pub leaf2: Voxel,
    pub bark: Voxel,
    pub soil: Voxel,
    pub candle: Voxel,
    pub warm: Voxel,
    pub window: Voxel,
    pub screen: Voxel,
    pub gilt_light: Voxel,
    pub emerald: Voxel,
    pub amber: Voxel,
    pub red_light: Voxel,
    pub glass_red: Voxel,
    pub glass_blue: Voxel,
    pub glass_gold: Voxel,
    pub glass_green: Voxel,
}

impl Paints {
    pub fn new(grid: &mut Grid) -> Self {
        use Finish::*;
        let mut p = |c: [f32; 3], f: Finish| grid.paint(c, f);
        let marble = p([0.8, 0.77, 0.71], Polished);
        let vein = p([0.64, 0.62, 0.59], Polished);
        let black = p([0.025, 0.025, 0.03], Polished);
        let rosso = p([0.32, 0.035, 0.03], Polished);
        let verde = p([0.02, 0.12, 0.07], Polished);
        let ivory = p([0.78, 0.7, 0.55], Matte);
        let gold = p([0.95, 0.62, 0.18], Metal);
        let old_gold = p([0.58, 0.36, 0.1], Metal);
        let bronze = p([0.32, 0.19, 0.08], Metal);
        let velvet = p([0.3, 0.012, 0.02], Matte);
        let damask = p([0.17, 0.008, 0.014], Matte);
        let thread = p([0.45, 0.24, 0.05], Matte);
        let wood = p([0.16, 0.065, 0.025], Polished);
        let wood2 = p([0.11, 0.045, 0.018], Polished);
        let ebony = p([0.06, 0.025, 0.012], Polished);
        let lapis = p([0.02, 0.05, 0.22], Polished);
        let stone = p([0.075, 0.068, 0.062], Polished);
        let stone2 = p([0.1, 0.088, 0.075], Polished);
        let joint = p([0.03, 0.028, 0.026], Matte);
        let linen = p([0.85, 0.82, 0.75], Matte);
        let leaf = p([0.035, 0.16, 0.045], Matte);
        let leaf2 = p([0.06, 0.24, 0.05], Matte);
        let bark = p([0.1, 0.05, 0.02], Matte);
        let soil = p([0.04, 0.025, 0.015], Matte);
        let candle = p([3.0, 1.7, 0.6], Glow);
        let warm = p([2.0, 1.35, 0.7], Glow);
        let window = p([2.2, 1.55, 0.85], Glow);
        let screen = p([0.45, 1.25, 2.0], Glow);
        let gilt_light = p([2.6, 1.6, 0.35], Glow);
        let emerald = p([0.3, 2.5, 0.8], Glow);
        let amber = p([2.4, 1.2, 0.2], Glow);
        let red_light = p([3.0, 0.3, 0.2], Glow);
        let glass_red = grid.paint_rgba([0.9, 0.06, 0.05, 0.55], Glass);
        let glass_blue = grid.paint_rgba([0.08, 0.2, 1.1, 0.55], Glass);
        let glass_gold = grid.paint_rgba([1.1, 0.7, 0.15, 0.55], Glass);
        let glass_green = grid.paint_rgba([0.08, 0.7, 0.25, 0.55], Glass);
        Self {
            marble,
            vein,
            black,
            rosso,
            verde,
            ivory,
            gold,
            old_gold,
            bronze,
            velvet,
            damask,
            thread,
            wood,
            wood2,
            ebony,
            lapis,
            stone,
            stone2,
            joint,
            linen,
            leaf,
            leaf2,
            bark,
            soil,
            candle,
            warm,
            window,
            screen,
            gilt_light,
            emerald,
            amber,
            red_light,
            glass_red,
            glass_blue,
            glass_gold,
            glass_green,
        }
    }
}

/// A round marble urn with its topiary tree, a few lanterns glowing among the leaves.
pub fn urn(grid: &mut Grid, p: &Paints, at: Vec2, radius: f32) {
    let r = radius;
    grid.shape(
        Vec3::new(at.x - r - 0.3, 0.0, at.y - r - 0.3),
        Vec3::new(at.x + r + 0.3, 1.1, at.y + r + 0.3),
        |c| {
            let d = Vec2::new(c.x - at.x, c.z - at.y).length();
            match c.y {
                y if y < 0.25 => (d < r + 0.2).then_some(p.black),
                y if y < 0.5 => (d < r).then_some(p.gold),
                y if y < 0.85 => {
                    (d < r - 0.1).then_some(if d < r - 0.4 { p.soil } else { p.marble })
                }
                _ => (d < r + 0.05 && d > r - 0.4).then_some(p.gold),
            }
        },
    );
    // The trunk, then three crowns, round, one above the other.
    grid.shape(
        Vec3::new(at.x - 0.4, 0.85, at.y - 0.4),
        Vec3::new(at.x + 0.4, 4.6, at.y + 0.4),
        |c| (Vec2::new(c.x - at.x, c.z - at.y).length() < 0.32).then_some(p.bark),
    );
    for (h, s) in [(4.4, 2.2), (6.0, 1.6), (7.2, 1.0)] {
        let center = Vec3::new(at.x, h, at.y);
        grid.shape(center - Vec3::splat(s), center + Vec3::splat(s), |c| {
            let d = c.distance(center);
            if d > s {
                return None;
            }
            let k = hash(grid_key(c), 7);
            Some(if d > s - 0.3 && k.is_multiple_of(37) {
                p.candle
            } else if k.is_multiple_of(3) {
                p.leaf2
            } else {
                p.leaf
            })
        });
    }
}

fn grid_key(c: Vec3) -> IVec3 {
    (c * 8.0).floor().as_ivec3()
}

/// A gilded bench with a velvet seat, long along x or along z, its middle at `at`.
pub fn bench(grid: &mut Grid, p: &Paints, at: Vec2, along_x: bool) {
    let (half_long, half_wide) = (1.55, 0.35);
    let local = |c: Vec3| {
        let d = Vec2::new(c.x - at.x, c.z - at.y);
        if along_x { d } else { Vec2::new(d.y, d.x) }
    };
    let extent = if along_x {
        Vec2::new(half_long, half_wide)
    } else {
        Vec2::new(half_wide, half_long)
    };
    grid.shape(
        Vec3::new(at.x - extent.x, 0.0, at.y - extent.y),
        Vec3::new(at.x + extent.x, 0.9, at.y + extent.y),
        |c| {
            let l = local(c);
            let end = l.x.abs() > half_long - 0.3;
            match c.y {
                // Scrolled legs at both ends.
                y if y < 0.4 => end.then_some(p.gold),
                y if y < 0.5 => Some(p.gold),
                y if y < 0.6 => Some(if end { p.gold } else { p.velvet }),
                // Armrests, curling up.
                y if y < 0.85 => (end && l.y.abs() < 0.3).then_some(p.gold),
                _ => None,
            }
        },
    );
}

/// A kiosk against a wall: a marble booth under a gilded cornice and a lapis dome, its screen
/// toward `facing`.
pub fn kiosk(grid: &mut Grid, p: &Paints, min: Vec2, max: Vec2, facing: Vec2) {
    let mid = (min + max) / 2.0;
    let half = (max - min) / 2.0;
    grid.shape(
        Vec3::new(min.x, 0.0, min.y),
        Vec3::new(max.x, 3.0, max.y),
        |c| {
            let edge = (c.x - min.x)
                .min(max.x - c.x)
                .min(c.z - min.y)
                .min(max.y - c.z)
                < 0.25;
            Some(if c.y < 0.3 {
                p.black
            } else if edge {
                p.marble
            } else {
                p.rosso
            })
        },
    );
    // The cornice, standing out all round, a line of light under it.
    grid.fill(
        Vec3::new(min.x - 0.25, 3.0, min.y - 0.25),
        Vec3::new(max.x + 0.25, 3.5, max.y + 0.25),
        p.gold,
    );
    // The dome, its ribs gilded, a finial on top.
    let r = half.x.min(half.y) * 0.95;
    let base = Vec3::new(mid.x, 3.5, mid.y);
    grid.shape(
        base - Vec3::new(r, 0.0, r),
        base + Vec3::new(r, r * 1.2 + 1.2, r),
        |c| {
            let d = c - base;
            let flat = Vec2::new(d.x, d.z);
            let e = (flat.length() / r).powi(2) + (d.y / (r * 1.2)).powi(2);
            if e <= 1.0 {
                let a = flat.y.atan2(flat.x);
                let rib = (a / TAU * 8.0).rem_euclid(1.0);
                return Some(if !(0.12..=0.88).contains(&rib) {
                    p.gold
                } else {
                    p.lapis
                });
            }
            (flat.length() < 0.2 && d.y < r * 1.2 + 1.0).then_some(p.gold)
        },
    );
    // The screen on the side it faces, framed in gold.
    let (lo, hi) = if facing.x.abs() > 0.5 {
        let x = if facing.x > 0.0 { max.x } else { min.x - 0.25 };
        (
            Vec3::new(x, 1.0, min.y + 0.5),
            Vec3::new(x + 0.25, 2.8, max.y - 0.5),
        )
    } else {
        let z = if facing.y > 0.0 { max.y } else { min.y - 0.25 };
        (
            Vec3::new(min.x + 0.5, 1.0, z),
            Vec3::new(max.x - 0.5, 2.8, z + 0.25),
        )
    };
    grid.shape(lo, hi, |c| {
        let inner = c.y > lo.y + 0.25
            && c.y < hi.y - 0.25
            && (if facing.x.abs() > 0.5 {
                c.z > lo.z + 0.25 && c.z < hi.z - 0.25
            } else {
                c.x > lo.x + 0.25 && c.x < hi.x - 0.25
            });
        Some(if inner { p.screen } else { p.gold })
    });
}

/// The station's map: a black marble pedestal, screens on its four faces, and an armillary sphere
/// over it, a small sun at its heart.
pub fn armillary(grid: &mut Grid, p: &Paints, at: Vec2) {
    grid.shape(
        Vec3::new(at.x - 1.0, 0.0, at.y - 1.0),
        Vec3::new(at.x + 1.0, 4.5, at.y + 1.0),
        |c| {
            let d = Vec2::new(c.x - at.x, c.z - at.y);
            let m = d.x.abs().max(d.y.abs());
            let side = d.x.abs().min(d.y.abs());
            Some(match c.y {
                y if y < 0.5 => p.black,
                y if y < 0.75 => p.gold,
                y if y < 1.0 => p.black,
                y if y < 3.8 => {
                    if m > 0.75 && side < 0.6 && y > 1.25 && y < 3.55 {
                        p.screen
                    } else if m > 0.75 && side < 0.85 {
                        p.gold
                    } else if m <= 0.75 {
                        p.black
                    } else {
                        return None;
                    }
                }
                y if y < 4.25 => p.gold,
                _ => {
                    if m < 0.5 {
                        p.black
                    } else {
                        return None;
                    }
                }
            })
        },
    );
    let center = Vec3::new(at.x, 5.9, at.y);
    let rings = [
        Quat::IDENTITY,
        Quat::from_rotation_x(PI / 2.0),
        Quat::from_rotation_z(0.41) * Quat::from_rotation_x(PI / 2.0 + 0.3),
    ];
    grid.shape(center - Vec3::splat(1.5), center + Vec3::splat(1.5), |c| {
        let d = c - center;
        if d.length() < 0.38 {
            return Some(p.gilt_light);
        }
        for turn in rings {
            let l = turn.inverse() * d;
            let off = Vec2::new(Vec2::new(l.x, l.z).length() - 1.25, l.y).length();
            if off < 0.15 {
                return Some(p.gold);
            }
        }
        None
    });
}

/// A chandelier hanging from `top` (metres up) at `at`: a chain, two gilded rings of candles, a
/// drop of light under them.
pub fn chandelier(grid: &mut Grid, p: &Paints, at: Vec2, top: f32) {
    let low = top - 4.5;
    let center = Vec3::new(at.x, low, at.y);
    grid.shape(
        center - Vec3::new(2.2, 0.8, 2.2),
        Vec3::new(at.x + 2.2, top, at.y + 2.2),
        |c| {
            let d = c - center;
            let r = Vec2::new(d.x, d.z).length();
            if r < 0.15 && d.y > 0.0 {
                return Some(p.gold);
            }
            for (ring, y) in [(1.9, 0.0), (1.2, 0.9)] {
                if (r - ring).abs() < 0.16 && (d.y - y).abs() < 0.13 {
                    return Some(p.gold);
                }
                // Candles all round, and the arms reaching out to them.
                let a = d.z.atan2(d.x);
                let k = (a / TAU * 16.0).rem_euclid(1.0);
                if (r - ring).abs() < 0.13 && !(0.1..=0.9).contains(&k) && d.y > y && d.y < y + 0.5
                {
                    return Some(if d.y > y + 0.25 { p.candle } else { p.linen });
                }
                let spoke = (a / TAU * 4.0).rem_euclid(1.0);
                if r < ring && !(0.03..=0.97).contains(&spoke) && (d.y - y).abs() < 0.13 {
                    return Some(p.gold);
                }
            }
            let drop = Vec3::new(d.x, d.y + 0.45, d.z).length();
            if drop < 0.4 {
                return Some(p.gilt_light);
            }
            None
        },
    );
}

/// A statue on its plinth: a robed figure holding up a sphere of light, a gilded halo behind its
/// head. `scale` 1 is 2.4 m from foot to sphere; the plinth is `plinth` metres.
pub fn statue(grid: &mut Grid, p: &Paints, at: Vec2, scale: f32, plinth: f32, facing: Vec2) {
    let s = scale;
    let half = 0.95 * s;
    grid.shape(
        Vec3::new(at.x - half - 0.25, 0.0, at.y - half - 0.25),
        Vec3::new(at.x + half + 0.25, plinth, at.y + half + 0.25),
        |c| {
            let d = Vec2::new(c.x - at.x, c.z - at.y);
            let m = d.x.abs().max(d.y.abs());
            let top = plinth - c.y;
            if top < 0.25 || c.y < 0.25 {
                Some(if top < 0.25 { p.gold } else { p.black })
            } else {
                (m < half).then_some(if m > half - 0.25 { p.verde } else { p.black })
            }
        },
    );
    // The figure, in its own frame: y up from the plinth's top, z toward where it looks.
    let base = Vec3::new(at.x, plinth, at.y);
    let forward = facing.normalize_or(Vec2::Y);
    let side = Vec2::new(-forward.y, forward.x);
    let local = |c: Vec3| {
        let d = Vec2::new(c.x - base.x, c.z - base.z);
        Vec3::new(d.dot(side), c.y - base.y, d.dot(forward)) / s
    };
    let segment = |q: Vec3, a: Vec3, b: Vec3| {
        let ab = b - a;
        let t = ((q - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
        q.distance(a + ab * t)
    };
    grid.shape(
        base - Vec3::new(1.2 * s, 0.0, 1.2 * s),
        base + Vec3::new(1.2 * s, 2.7 * s, 1.2 * s),
        |c| {
            let q = local(c);
            // The sphere it holds up, and the arms raised to it.
            let orb = Vec3::new(0.0, 2.3, 0.15);
            if q.distance(orb) < 0.22 {
                return Some(p.gilt_light);
            }
            for x in [-1.0f32, 1.0] {
                let shoulder = Vec3::new(0.2 * x, 1.45, 0.0);
                let hand = Vec3::new(0.12 * x, 2.1, 0.12);
                if segment(q, shoulder, hand) < 0.075 {
                    return Some(p.marble);
                }
            }
            // A halo behind the head.
            let halo = Vec3::new(0.0, 1.7, -0.18);
            let hd = q - halo;
            if hd.z.abs() < 0.05 && (Vec2::new(hd.x, hd.y).length() - 0.3).abs() < 0.05 {
                return Some(p.gold);
            }
            // Head, shoulders, the robe falling wide to the feet, its hem gilded.
            if q.distance(Vec3::new(0.0, 1.68, 0.02)) < 0.14 {
                return Some(p.marble);
            }
            if q.y < 1.52 && q.y > 0.0 {
                let t = q.y / 1.52;
                let rx = 0.3 - 0.08 * t + 0.08 * (1.0 - t).powi(3);
                let rz = 0.2 - 0.04 * t + 0.08 * (1.0 - t).powi(3);
                if (q.x / rx).powi(2) + (q.z / rz).powi(2) < 1.0 {
                    return Some(if q.y < 0.08 || (q.y > 0.95 && q.y < 1.0) {
                        p.gold
                    } else {
                        p.marble
                    });
                }
            }
            None
        },
    );
}

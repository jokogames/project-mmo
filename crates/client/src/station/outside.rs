//! What is seen of the giant station from its deck: kilometres of it, in voxels the larger the
//! farther (2 m near, 8 m, 16 m, 48 m for what is tens of kilometres away).
//!
//! - The hull the deck is set in, its apron reaching out past the spaceport's mouth, two
//!   lighthouses at its prow.
//! - Two crowns of baroque towers all round, tier on tier of marble and gold up to their domes,
//!   lanterns and needles, lit window by window; skyways between the nearest.
//! - Straight ahead of the spaceport's mouth, kilometres away, the Nave: a palace six kilometres
//!   wide in three tiers, under a great dome, between two campaniles.
//! - Two habitat rings turning at the speed that gives them a full gravity, facing the mouth: one
//!   five kilometres across, a giant arch over the view ahead; one more than ten, rising behind
//!   the Nave.
//! - Solar sails high up either side, in frames of gold, lit from beneath by the Sun.
//! - Sister stations in the sky, globes and spires tens of kilometres off.
//!
//! The Sun is below the deck, so all of it stands against the Milky Way, lit from beneath, its
//! windows glowing.

use std::f32::consts::{FRAC_PI_2, SQRT_2, TAU};

use bevy::prelude::*;
use mmo_protocol::procgen::Rng;

use super::baroque::Paints;
use crate::voxel::{Grid, MeshQueue, hash, spawn_grid};

/// A habitat ring: it turns about its axis, this many radians a second.
#[derive(Component)]
pub struct Spin(pub f32);

/// The middle of the deck, in the deck's plane (x, z): everything is laid out round it.
const HUB: Vec2 = Vec2::new(6.0, -100.0);
/// The way the spaceport's mouth looks (-z), as an angle in the deck's plane from +x toward +z.
const AHEAD: f32 = -FRAC_PI_2;
/// The ring arching across the view ahead of the spaceport's mouth, facing it: its centre far
/// below, its radius.
const ARCH_CENTER: Vec3 = Vec3::new(HUB.x, -2000.0, -900.0);
const ARCH_RADIUS: f32 = 2600.0;

pub fn spawn_outside(aboard: &mut ChildSpawnerCommands, queue: &mut MeshQueue) {
    // The hull hides the Sun from the deck: it alone casts shadows.
    spawn_grid(aboard, &hull(), queue, true);
    for grid in [near(), middle(), grand(), far()] {
        spawn_grid(aboard, &grid, queue, false);
    }

    // The rings, turning as fast as gives their rim the pull of the Earth: ω² r = g.
    // Both face the spaceport's mouth (their axis along z).
    // The arch has no spokes: they would sweep through the deck.
    for (center, radius, stand, spokes, voxel) in [
        (
            ARCH_CENTER,
            ARCH_RADIUS,
            Quat::from_rotation_x(FRAC_PI_2),
            false,
            16.0,
        ),
        (
            Vec3::new(HUB.x, -1200.0, -9500.0),
            5400.0,
            Quat::from_rotation_x(FRAC_PI_2),
            true,
            32.0,
        ),
    ] {
        let ring = ring(radius, spokes, voxel);
        aboard
            .spawn((
                Spin((9.81 / radius).sqrt()),
                Transform::from_translation(center).with_rotation(stand),
                Visibility::default(),
            ))
            .with_children(|turning| spawn_grid(turning, &ring, queue, false));
    }
}

/// Whether a tower standing here would run into the arching ring.
fn under_the_arch(at: Vec2, half: f32) -> bool {
    let clear = half + ARCH_RADIUS * 0.04 + 60.0;
    (at.y - ARCH_CENTER.z).abs() < clear && (at.x - ARCH_CENTER.x).abs() < ARCH_RADIUS + clear
}

/// The apron's corners, x then z.
const APRON: (f32, f32, f32, f32) = (-170.0, 190.0, -430.0, 40.0);

/// The hull the deck is set in, reaching out past the spaceport's mouth as an apron, gilded at its
/// edge, lanes of old gold running out to its prow: voxels of 2 m.
fn hull() -> Grid {
    // Its top just under the deck's voxels.
    let mut grid = Grid::with_origin(2.0, Vec3::new(0.0, -0.5, 0.0));
    let p = Paints::new(&mut grid);
    let v = Vec3::new;
    let (x0, x1, z0, z1) = APRON;
    grid.shape(v(x0, -44.5, z0), v(x1, -0.5, z1), |c| {
        let edge = (c.x - x0).min(x1 - c.x).min(c.z - z0).min(z1 - c.z);
        let top = -0.5 - c.y;
        if top > 2.0 && edge > 2.0 {
            return None;
        }
        Some(if edge < 2.0 && top < 2.0 {
            p.gold
        } else if edge < 2.0 && ((c.y / 6.0).floor() as i32).rem_euclid(2) == 0 {
            p.window
        } else if c.z < -216.0 && (c.x - HUB.x).rem_euclid(36.0) < 2.0 {
            p.old_gold
        } else {
            p.stone
        })
    });
    grid
}

/// The lighthouses at the apron's prow, the nearest towers and their skyways: voxels of 2 m.
fn near() -> Grid {
    let mut grid = Grid::with_origin(2.0, Vec3::new(0.0, -0.5, 0.0));
    let p = Paints::new(&mut grid);
    let v = Vec3::new;
    let mut rng = Rng::new(0xE7E2);
    let (x0, x1, z0, _) = APRON;

    // Two lighthouses at the prow's corners.
    for x in [x0 + 12.0, x1 - 12.0] {
        let at = v(x, 0.0, z0 + 12.0);
        grid.shape(at - v(7.0, 0.0, 7.0), at + v(7.0, 130.0, 7.0), |c| {
            let d = (c - at).with_y(0.0);
            let m = d.x.abs().max(d.z.abs());
            let y = c.y;
            if y < 96.0 {
                (m < 7.0 && m > 3.0).then_some(if y.rem_euclid(24.0) < 2.0 {
                    p.gold
                } else {
                    p.marble
                })
            } else if y < 108.0 {
                (m < 5.0).then_some(if m < 3.0 { p.candle } else { p.gold })
            } else if y < 126.0 {
                (d.length() < 4.0 * (1.0 - (y - 108.0) / 18.0) + 1.0).then_some(p.gold)
            } else {
                (d.length() < 1.5).then_some(p.red_light)
            }
        });
    }

    // The nearest crown of towers, all round but for the view ahead of the mouth.
    let mut placed = Vec::new();
    let count = 13;
    for i in 0..count {
        let angle =
            AHEAD + 0.55 + i as f32 / (count - 1) as f32 * (TAU - 1.1) + rng.range(-0.08, 0.08);
        let at = HUB + Vec2::from_angle(angle) * rng.range(400.0, 900.0);
        let half = rng.range(24.0, 50.0);
        let height = rng.range(280.0, 950.0);
        if under_the_arch(at, half) {
            continue;
        }
        tower(&mut grid, &p, at.extend(-240.0), half, height + 240.0, i);
        placed.push((at, half, height));
    }
    // Skyways between neighbours close enough.
    for pair in placed.windows(2) {
        let ((a, ha, ya), (b, hb, yb)) = (pair[0], pair[1]);
        if a.distance(b) < 700.0 {
            let y = ya.min(yb) * 0.55;
            let dir = (b - a).normalize();
            skyway(&mut grid, &p, a + dir * ha * 0.6, b - dir * hb * 0.6, y);
        }
    }
    grid
}

/// The second crown of towers, farther and higher: voxels of 8 m.
fn middle() -> Grid {
    let mut grid = Grid::new(8.0);
    let p = Paints::new(&mut grid);
    let mut rng = Rng::new(0x51DE);
    let count = 20;
    for i in 0..count {
        let angle =
            AHEAD + 0.35 + i as f32 / (count - 1) as f32 * (TAU - 0.7) + rng.range(-0.06, 0.06);
        let at = HUB + Vec2::from_angle(angle) * rng.range(1400.0, 3300.0);
        let half = rng.range(60.0, 140.0);
        let height = rng.range(700.0, 2400.0);
        if under_the_arch(at, half) {
            continue;
        }
        tower(
            &mut grid,
            &p,
            at.extend(-900.0),
            half,
            height + 900.0,
            100 + i,
        );
    }
    grid
}

/// The Nave, its campaniles, the solar sails: voxels of 16 m.
fn grand() -> Grid {
    let mut grid = Grid::new(16.0);
    let p = Paints::new(&mut grid);
    let v = Vec3::new;

    // The Nave: three tiers, each narrower, the dome on its drum over the last.
    let c = Vec2::new(HUB.x, -4000.0);
    let tiers = [
        (-1400.0, -200.0, 3100.0, 560.0),
        (-200.0, 420.0, 2500.0, 460.0),
        (420.0, 900.0, 1700.0, 360.0),
    ];
    for (n, (y0, y1, hx, hz)) in tiers.into_iter().enumerate() {
        palace(
            &mut grid,
            &p,
            v(c.x - hx, y0, c.y - hz),
            v(c.x + hx, y1, c.y + hz),
            n as u32,
        );
    }
    let crown = v(c.x, 900.0, c.y);
    drum(&mut grid, &p, crown, 560.0, 240.0);
    dome(&mut grid, &p, crown + Vec3::Y * 240.0, 600.0, 700.0);
    let lantern = crown + Vec3::Y * 940.0;
    drum(&mut grid, &p, lantern, 90.0, 160.0);
    dome(&mut grid, &p, lantern + Vec3::Y * 160.0, 100.0, 120.0);
    needle(&mut grid, &p, lantern + Vec3::Y * 270.0, 24.0, 420.0);
    // The campaniles either side, and lesser domes along the second tier.
    for side in [-1.0f32, 1.0] {
        tower(
            &mut grid,
            &p,
            v(c.x + side * 2850.0, -1400.0, c.y),
            200.0,
            3400.0,
            7 + side as u32,
        );
        for k in 1..=2 {
            let at = v(c.x + side * k as f32 * 800.0, 420.0, c.y);
            drum(&mut grid, &p, at, 150.0, 90.0);
            dome(&mut grid, &p, at + Vec3::Y * 90.0, 160.0, 190.0);
            needle(&mut grid, &p, at + Vec3::Y * 270.0, 16.0, 140.0);
        }
    }

    // Solar sails high up either side, along the deck's line, on a spine of bronze held up by
    // pylons; panels of lapis in frames of gold.
    for side in [-1.0f32, 1.0] {
        let x = HUB.x + side * 1700.0;
        let (za, zb, y) = (-2600.0, 1800.0, 1500.0);
        grid.fill(v(x - 16.0, y - 32.0, za), v(x + 16.0, y, zb), p.bronze);
        for z in [za + 200.0, zb - 200.0] {
            grid.fill(
                v(x - 24.0, -900.0, z - 24.0),
                v(x + 24.0, y, z + 24.0),
                p.bronze,
            );
        }
        for k in 0..10 {
            let z0 = za + k as f32 * 440.0;
            let (lo, hi) = (
                v(x - 620.0, y, z0 + 20.0),
                v(x + 620.0, y + 16.0, z0 + 420.0),
            );
            grid.shape(lo, hi, |c| {
                let edge = (c.x - lo.x).min(hi.x - c.x).min(c.z - lo.z).min(hi.z - c.z);
                let line = (c.x - x).rem_euclid(80.0) < 16.0 || (c.z - z0).rem_euclid(100.0) < 16.0;
                Some(if edge < 24.0 || line { p.gold } else { p.lapis })
            });
        }
    }
    grid
}

/// Sister stations, tens of kilometres off: voxels of 48 m.
fn far() -> Grid {
    let mut grid = Grid::new(48.0);
    let p = Paints::new(&mut grid);
    let mut rng = Rng::new(0xFA2);
    for i in 0..9u32 {
        let azimuth = rng.range(0.0, TAU);
        let elevation = rng.range(0.08, 1.2);
        let distance = rng.range(11_000.0, 24_000.0);
        let dir = Vec3::new(
            azimuth.cos() * elevation.cos(),
            elevation.sin(),
            azimuth.sin() * elevation.cos(),
        );
        let center = Vec3::new(HUB.x, 0.0, HUB.y) + dir * distance;
        let r = rng.range(500.0, 1500.0);
        globe(&mut grid, &p, center, r, i);
        if i % 3 == 1 {
            // A ring round it.
            let (inner, outer) = (r * 1.45, r * 1.75);
            grid.shape(
                center - Vec3::new(outer, 48.0, outer),
                center + Vec3::new(outer, 48.0, outer),
                |c| {
                    let d = (c - center).with_y(0.0).length();
                    (d > inner && d < outer).then_some(if d < inner + 60.0 || d > outer - 60.0 {
                        p.gold
                    } else {
                        p.ivory
                    })
                },
            );
        } else if i % 3 == 2 {
            // Spires standing on it.
            for k in 0..3 {
                let a = k as f32 / 3.0 * TAU + i as f32;
                let foot = center + Vec3::new(a.cos() * r * 0.35, r * 0.8, a.sin() * r * 0.35);
                tower(&mut grid, &p, foot, r * 0.18, r * 1.2, 300 + i * 3 + k);
            }
        }
    }
    grid
}

/// A baroque tower from its foot: a square base, then octagonal tiers narrowing as they rise,
/// each crowned with a gilded cornice, rows of windows lit here and there; over the last tier a
/// dome ribbed in gold, a lantern, a needle and its red light.
fn tower(grid: &mut Grid, p: &Paints, foot: Vec3, half: f32, height: f32, seed: u32) {
    let s = grid.scale;
    // Windows and storeys grow with the voxels, so they still read.
    let k = (s / 2.0).max(1.0);
    let tiers = 4;
    let tier_height = height / tiers as f32;
    let top_r = half * (1.0 - 0.17 * (tiers as f32 - 1.0));
    let dome_h = top_r * 0.9;
    let roof = foot.y + height;
    let lantern_r = (top_r * 0.22).max(s);
    let needle_h = (height * 0.06).max(6.0 * s);
    let top = roof + dome_h + 4.0 * k * 2.5 + needle_h + 2.0 * s;
    grid.shape(
        Vec3::new(foot.x - half, foot.y, foot.z - half),
        Vec3::new(foot.x + half, top, foot.z + half),
        |c| {
            let d = Vec2::new(c.x - foot.x, c.z - foot.z);
            let y = c.y - foot.y;
            if y < height {
                let tier = (y / tier_height).floor().min(tiers as f32 - 1.0);
                let r = half * (1.0 - 0.17 * tier);
                // Square at the foot, octagonal above.
                let m = if tier < 1.0 {
                    d.x.abs().max(d.y.abs())
                } else {
                    d.x.abs()
                        .max(d.y.abs())
                        .max((d.x.abs() + d.y.abs()) / SQRT_2)
                };
                if m > r || m < r - s * 1.5 {
                    return None;
                }
                let in_tier = y - tier * tier_height;
                if in_tier > tier_height - s * 2.0 || in_tier < s {
                    return Some(p.gold);
                }
                // Pilasters at the corners, windows between.
                let along = d.x.abs().min(d.y.abs());
                if along > r * 0.75 {
                    return Some(p.ivory);
                }
                let (row_h, col_w) = (10.0 * k, 6.0 * k);
                let row = (y / row_h).floor() as i32;
                // Lit storey by storey, a few bays at a time, in bands that draw as one.
                let col = (along / (3.0 * col_w)).floor() as i32;
                let lit = hash(IVec3::new(row, col, seed as i32), 3) % 5 < 2;
                let opening = y.rem_euclid(row_h) < 0.45 * row_h;
                return Some(if opening && lit { p.window } else { p.marble });
            }
            let dy = y - height;
            let flat = d.length();
            if dy < dome_h {
                let outer = (flat / top_r).powi(2) + (dy / dome_h).powi(2);
                let inner = (flat / (top_r - 1.5 * s)).powi(2) + (dy / (dome_h - 1.5 * s)).powi(2);
                if outer > 1.0 || inner < 1.0 {
                    return None;
                }
                let rib = (d.y.atan2(d.x) / TAU * 12.0).rem_euclid(1.0);
                return Some(if !(0.12..=0.88).contains(&rib) {
                    p.gold
                } else {
                    p.lapis
                });
            }
            let dy = dy - dome_h;
            let lantern_h = 4.0 * k * 2.5;
            if dy < lantern_h {
                return (flat < lantern_r).then_some(if flat < lantern_r - s * 0.9 {
                    p.window
                } else {
                    p.gold
                });
            }
            let dy = dy - lantern_h;
            if dy < needle_h {
                return (flat < lantern_r * 0.6 * (1.0 - dy / needle_h) + s * 0.5)
                    .then_some(p.gold);
            }
            (flat < s).then_some(p.red_light)
        },
    );
}

/// A covered skyway between two towers at a height: a gallery lit along its sides, a gilded
/// roof, and an arch beneath springing from both towers.
fn skyway(grid: &mut Grid, p: &Paints, a: Vec2, b: Vec2, y: f32) {
    let s = grid.scale;
    let (half_w, gallery_h, sag) = (5.0, 8.0, a.distance(b) * 0.18);
    let along = (b - a).normalize();
    let length = a.distance(b);
    let lo = a.min(b) - Vec2::splat(half_w + s);
    let hi = a.max(b) + Vec2::splat(half_w + s);
    grid.shape(
        Vec3::new(lo.x, y - sag - s, lo.y),
        Vec3::new(hi.x, y + gallery_h + s, hi.y),
        |c| {
            let q = Vec2::new(c.x, c.z) - a;
            let t = q.dot(along);
            let across = q.perp_dot(along).abs();
            if !(0.0..=length).contains(&t) || across > half_w {
                return None;
            }
            let h = c.y - y;
            let u = t / length;
            // The arch's underside: down at the towers, up to the gallery in the middle.
            let arch = -sag * (1.0 - 4.0 * u * (1.0 - u));
            if h < 0.0 {
                return (h > arch && h < arch + 2.0 * s).then_some(p.ivory);
            }
            if h < s {
                return Some(p.marble);
            }
            if h > gallery_h - s {
                return Some(if across > half_w - s {
                    p.gold
                } else {
                    p.old_gold
                });
            }
            (across > half_w - s).then_some(if (t / 6.0).floor() as i32 % 2 == 0 {
                p.window
            } else {
                p.ivory
            })
        },
    );
}

/// A palace block: a hollow box faced with pilasters, string courses of gold and tall windows lit
/// here and there, a gilded cornice round a roof of lapis ribbed in old gold.
fn palace(grid: &mut Grid, p: &Paints, min: Vec3, max: Vec3, seed: u32) {
    let s = grid.scale;
    grid.shape(min, max, |c| {
        let dx = (c.x - min.x).min(max.x - c.x);
        let dz = (c.z - min.z).min(max.z - c.z);
        let wall = dx.min(dz);
        let below_top = max.y - c.y;
        if wall > 2.0 * s && below_top > 2.0 * s && c.y - min.y > s {
            return None;
        }
        if below_top < 2.0 * s {
            if wall < 2.0 * s {
                return Some(p.gold);
            }
            let rib = (c.x / s).floor() as i32 % 10 == 0 || (c.z / s).floor() as i32 % 10 == 0;
            return Some(if rib { p.old_gold } else { p.lapis });
        }
        if c.y - min.y < s {
            return Some(p.bronze);
        }
        let along = if dx < dz { c.z } else { c.x };
        let (a, j) = (
            (along / s).floor() as i32,
            ((c.y - min.y) / s).floor() as i32,
        );
        if a.rem_euclid(16) == 0 {
            return Some(p.ivory);
        }
        if j.rem_euclid(12) == 11 {
            return Some(p.gold);
        }
        let (wa, wj) = (a.rem_euclid(4), j.rem_euclid(6));
        let opening = (1..=2).contains(&wa) && (1..=4).contains(&wj);
        let lit = hash(IVec3::new(a.div_euclid(4), j.div_euclid(6), seed as i32), 7) % 5 < 3;
        Some(if opening && lit { p.window } else { p.marble })
    });
}

/// A drum: a round wall of columns and lit windows, from `base` up.
fn drum(grid: &mut Grid, p: &Paints, base: Vec3, r: f32, h: f32) {
    let s = grid.scale;
    grid.shape(
        base - Vec3::new(r, 0.0, r),
        base + Vec3::new(r, h, r),
        |c| {
            let d = (c - base).with_y(0.0).length();
            if d > r || d < r - 1.5 * s {
                return None;
            }
            let up = c.y - base.y;
            if up < s || up > h - s {
                return Some(p.gold);
            }
            let k = ((c.z - base.z).atan2(c.x - base.x) / TAU * (TAU * r / (3.0 * s)).max(8.0))
                .rem_euclid(1.0);
            Some(if k < 0.5 { p.window } else { p.ivory })
        },
    );
}

/// A dome: half an ellipsoid shell over `base`, ribbed in gold over lapis.
fn dome(grid: &mut Grid, p: &Paints, base: Vec3, r: f32, h: f32) {
    let s = grid.scale;
    grid.shape(
        base - Vec3::new(r, 0.0, r),
        base + Vec3::new(r, h, r),
        |c| {
            let d = (c - base).with_y(0.0);
            let up = c.y - base.y;
            let outer = (d.length() / r).powi(2) + (up / h).powi(2);
            let inner = (d.length() / (r - 1.5 * s)).powi(2) + (up / (h - 1.5 * s)).powi(2);
            if outer > 1.0 || inner < 1.0 {
                return None;
            }
            let rib = (d.z.atan2(d.x) / TAU * 16.0).rem_euclid(1.0);
            Some(if !(0.1..=0.9).contains(&rib) {
                p.gold
            } else {
                p.lapis
            })
        },
    );
}

/// A gilded needle from `base`, its light at the tip.
fn needle(grid: &mut Grid, p: &Paints, base: Vec3, r: f32, h: f32) {
    let s = grid.scale;
    grid.shape(
        base - Vec3::new(r, 0.0, r),
        base + Vec3::new(r, h + s, r),
        |c| {
            let d = (c - base).with_y(0.0).length();
            let up = c.y - base.y;
            if up > h {
                return (d < s).then_some(p.red_light);
            }
            (d < r * (1.0 - up / h) + s * 0.5).then_some(p.gold)
        },
    );
}

/// A sister station: a globe, its belts of windows, gold meridians, a cap of lapis, a needle.
fn globe(grid: &mut Grid, p: &Paints, center: Vec3, r: f32, seed: u32) {
    let s = grid.scale;
    grid.shape(center - Vec3::splat(r), center + Vec3::splat(r), |c| {
        let d = c - center;
        let l = d.length();
        if l > r || l < r - 1.5 * s {
            return None;
        }
        let lat = (d.y / l).asin();
        let lon = d.z.atan2(d.x);
        if lat > 0.95 {
            return Some(p.lapis);
        }
        if (lon / TAU * 16.0).rem_euclid(1.0) < 0.08 || lat.abs() < 0.03 {
            return Some(p.gold);
        }
        let belt = (lat / 0.16).floor() as i32;
        let lit = !hash(
            IVec3::new(belt, (lon / TAU * 64.0).floor() as i32, seed as i32),
            11,
        )
        .is_multiple_of(3);
        Some(if (lat / 0.16).rem_euclid(1.0) < 0.4 && lit {
            p.window
        } else {
            p.ivory
        })
    });
    needle(grid, p, center + Vec3::Y * (r - s), r * 0.06, r * 0.5);
}

/// A habitat ring in its own frame (its axis along y): a hollow torus of ivory, gilded bands
/// round it, windows all along its inner face; spokes to a hub if it has them.
fn ring(radius: f32, spokes: bool, s: f32) -> Grid {
    let mut grid = Grid::with_origin(s, Vec3::splat(-s / 2.0));
    let p = Paints::new(&mut grid);
    let tube = radius * 0.04;
    let reach = radius + tube + s;
    let bays = (TAU * radius / (s * 4.0)).round();
    grid.shape(
        Vec3::new(-reach, -tube - s, -reach),
        Vec3::new(reach, tube + s, reach),
        |c| {
            let r = Vec2::new(c.x, c.z).length();
            if (r - radius).abs() > tube {
                return None;
            }
            let off = Vec2::new(r - radius, c.y).length();
            if off > tube || off < tube - s * 1.5 {
                return None;
            }
            let a = c.z.atan2(c.x) / TAU;
            if (a * 64.0).rem_euclid(1.0) < 0.05 {
                return Some(p.gold);
            }
            if r < radius - tube * 0.6 && c.y.abs() < tube * 0.5 {
                return Some(if (a * bays).rem_euclid(1.0) < 0.5 {
                    p.window
                } else {
                    p.ivory
                });
            }
            Some(p.ivory)
        },
    );
    if !spokes {
        return grid;
    }
    // Six spokes and the hub.
    let w = tube * 0.3;
    for k in 0..6 {
        let dir = Vec2::from_angle(k as f32 / 6.0 * TAU);
        let end = dir * (radius - tube);
        let (lo, hi) = (
            end.min(Vec2::ZERO) - Vec2::splat(w),
            end.max(Vec2::ZERO) + Vec2::splat(w),
        );
        grid.shape(Vec3::new(lo.x, -w, lo.y), Vec3::new(hi.x, w, hi.y), |c| {
            let q = Vec2::new(c.x, c.z);
            let along = q.dot(dir);
            let across = q.perp_dot(dir).abs();
            (along > 0.0 && along < radius - tube && across < w).then_some(p.bronze)
        });
    }
    let hub = tube * 2.5;
    grid.shape(Vec3::splat(-hub), Vec3::splat(hub), |c| {
        let r = Vec2::new(c.x, c.z).length();
        (r < hub && c.y.abs() < tube * 1.5).then_some(if c.y.abs() > tube * 1.2 {
            p.gold
        } else {
            p.ivory
        })
    });
    grid
}

/// The rings turn.
pub fn spin(time: Res<Time>, mut rings: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut rings {
        transform.rotate_local_y(spin.0 * time.delta_secs());
    }
}

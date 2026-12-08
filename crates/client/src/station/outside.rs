//! What is seen of the giant station from its deck, in voxels of metres: the hull the deck is set
//! in; baroque towers all round, tier on tier of marble and gold up to their domes, lanterns and
//! needles, lit window by window; two habitat rings more than a kilometre across rising over the
//! horizon, gilded, turning; solar sails far out in frames of gold. The Sun is below the deck, so
//! all of it stands dark against the Milky Way, lit from beneath, its windows glowing.

use bevy::prelude::*;
use mmo_protocol::procgen::Rng;

use super::baroque::Paints;
use crate::voxel::{Grid, VoxelMaterials, hash, spawn_grid};

/// A habitat ring: it turns slowly about its axis.
#[derive(Component)]
pub struct Spin(pub f32);

/// The station's towers' voxels are this many metres a side.
const TOWER_VOXEL: f32 = 2.0;
/// The rings' voxels.
const RING_VOXEL: f32 = 8.0;

pub fn spawn_outside(
    aboard: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &VoxelMaterials,
) {
    // Its top just under the deck's voxels.
    let mut grid = Grid::with_origin(TOWER_VOXEL, Vec3::new(0.0, -0.5, 0.0));
    let p = Paints::new(&mut grid);
    let v = Vec3::new;
    let mut rng = Rng::new(0xE7E2);

    // The hull the deck is set in, reaching out past the spaceport's mouth as an apron, gilded
    // at its edge.
    grid.shape(v(-110.0, -44.5, -300.0), v(130.0, -0.5, 40.0), |c| {
        let edge = (c.x + 110.0).min(130.0 - c.x).min(c.z + 300.0).min(40.0 - c.z);
        let top = -0.5 - c.y;
        if top > 2.0 && edge > 2.0 {
            return None;
        }
        Some(if edge < 2.0 && top < 2.0 {
            p.gold
        } else if edge < 2.0 && ((c.y / 6.0).floor() as i32).rem_euclid(2) == 0 {
            p.window
        } else {
            p.stone
        })
    });

    // Towers all round the deck, near and far.
    for i in 0..14 {
        let angle = i as f32 / 14.0 * std::f32::consts::TAU + rng.range(-0.15, 0.15);
        let distance = rng.range(350.0, 1100.0);
        let at = Vec2::new(angle.cos() * distance + 10.0, angle.sin() * distance - 100.0);
        let half = rng.range(18.0, 40.0);
        let height = rng.range(120.0, 520.0);
        tower(&mut grid, &p, at, half, height, i);
    }

    // Solar sails, far out either side, raised on masts, in frames of gold.
    for side in [-1.0f32, 1.0] {
        let x = side * 1700.0;
        grid.fill(v(x - 6.0, -100.0, -306.0), v(x + 6.0, 60.0, -294.0), p.bronze);
        grid.fill(v(x - 3.0, 58.0, -900.0), v(x + 3.0, 62.0, 420.0), p.gold);
        for k in 0..6 {
            let z0 = -900.0 + k as f32 * 220.0;
            grid.shape(v(x - 180.0, 62.0, z0), v(x + 180.0, 64.0, z0 + 200.0), |c| {
                let edge = (c.x - (x - 180.0)).min(x + 180.0 - c.x).min(c.z - z0).min(z0 + 200.0 - c.z);
                let grid_line = (c.x - x).rem_euclid(30.0) < 2.0 || (c.z - z0).rem_euclid(25.0) < 2.0;
                Some(if edge < 4.0 || grid_line { p.gold } else { p.lapis })
            });
        }
    }
    spawn_grid(aboard, &grid, meshes, materials);

    // Two habitat rings, standing across the deck's line, one behind the cabin, one beyond the
    // spaceport's mouth: arches climbing out of the horizon.
    for (center, radius) in [
        (v(0.0, -250.0, 1100.0), 800.0),
        (v(0.0, -300.0, -1700.0), 1000.0),
    ] {
        let ring = ring(radius);
        // Turned so the ring stands upright, across the deck (its axis along x).
        let stand = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        aboard
            .spawn((
                Spin(0.01),
                Transform::from_translation(center).with_rotation(stand),
                Visibility::default(),
            ))
            .with_children(|turning| spawn_grid(turning, &ring, meshes, materials));
    }
}

/// A baroque tower: a square base, then octagonal tiers narrowing as they rise, each crowned with a
/// gilded cornice, a dome, a lantern and a needle; rows of windows lit here and there.
fn tower(grid: &mut Grid, p: &Paints, at: Vec2, half: f32, height: f32, seed: u32) {
    let base = -60.0;
    let tiers = 4;
    let tier_height = height / tiers as f32;
    let dome = half * 0.55;
    let top = height + dome + 30.0;
    let s = TOWER_VOXEL;
    grid.shape(
        Vec3::new(at.x - half, base, at.y - half),
        Vec3::new(at.x + half, top, at.y + half),
        |c| {
            let d = Vec2::new(c.x - at.x, c.z - at.y);
            let y = c.y;
            if y < height {
                let tier = ((y.max(0.0)) / tier_height).floor().min(tiers as f32 - 1.0);
                let r = half * (1.0 - 0.17 * tier);
                // Square at the foot, octagonal above.
                let m = if tier < 1.0 {
                    d.x.abs().max(d.y.abs())
                } else {
                    d.x.abs()
                        .max(d.y.abs())
                        .max((d.x.abs() + d.y.abs()) / std::f32::consts::SQRT_2)
                };
                if m > r || m < r - s * 1.5 {
                    return None;
                }
                let in_tier = y.max(0.0) - tier * tier_height;
                if in_tier > tier_height - s * 2.0 || in_tier < s {
                    return Some(p.gold);
                }
                // Pilasters at the corners, windows between.
                let along = d.x.abs().min(d.y.abs());
                if along > r * 0.75 {
                    return Some(p.ivory);
                }
                let row = (y / 10.0).floor() as i32;
                let col = (along / 6.0).floor() as i32;
                let lit = hash(IVec3::new(row, col, seed as i32), 3) % 5 < 2;
                return Some(if (y.rem_euclid(10.0)) < 4.0 && (along.rem_euclid(6.0)) < 3.0 && lit {
                    p.window
                } else {
                    p.marble
                });
            }
            // The dome on the last tier, ribbed in gold; the lantern; the needle and its light.
            let r = half * (1.0 - 0.17 * (tiers as f32 - 1.0));
            let dy = y - height;
            let flat = d.length();
            if dy < dome {
                let e = (flat / r).powi(2) + (dy / dome).powi(2);
                if e > 1.0 || e < 0.75 {
                    return None;
                }
                let a = d.y.atan2(d.x);
                let rib = (a / std::f32::consts::TAU * 12.0).rem_euclid(1.0);
                return Some(if !(0.1..=0.9).contains(&rib) { p.gold } else { p.lapis });
            }
            let dy = dy - dome;
            if dy < 10.0 {
                return (flat < r * 0.2).then_some(if flat < r * 0.15 { p.window } else { p.gold });
            }
            if dy < 28.0 {
                return (flat < 2.0 * (1.0 - (dy - 10.0) / 18.0) + 0.5).then_some(p.gold);
            }
            (flat < 2.0).then_some(p.red_light)
        },
    );
}

/// A habitat ring in its own frame (its axis along y): a hollow torus of ivory, gilded bands
/// round it, windows all along its inner face; spokes to a hub.
fn ring(radius: f32) -> Grid {
    let s = RING_VOXEL;
    let mut grid = Grid::with_origin(s, Vec3::splat(-s / 2.0));
    let p = Paints::new(&mut grid);
    let tube = radius * 0.04;
    let reach = radius + tube + s;
    grid.shape(Vec3::new(-reach, -tube - s, -reach), Vec3::new(reach, tube + s, reach), |c| {
        let flat = Vec2::new(c.x, c.z);
        let r = flat.length();
        let off = Vec2::new(r - radius, c.y).length();
        if off > tube || off < tube - s * 1.5 {
            return None;
        }
        let a = c.z.atan2(c.x);
        let band = (a / std::f32::consts::TAU * 48.0).rem_euclid(1.0) < 0.06;
        if band {
            return Some(p.gold);
        }
        if r < radius - tube * 0.6 && c.y.abs() < tube * 0.5 {
            let k = (a / std::f32::consts::TAU * 480.0).rem_euclid(1.0);
            return Some(if k < 0.5 { p.window } else { p.ivory });
        }
        Some(p.ivory)
    });
    // Six spokes and the hub.
    for k in 0..6 {
        let a = k as f32 / 6.0 * std::f32::consts::TAU;
        let dir = Vec2::new(a.cos(), a.sin());
        let w = tube * 0.3;
        grid.shape(Vec3::new(-reach, -w, -reach), Vec3::new(reach, w, reach), |c| {
            let q = Vec2::new(c.x, c.z);
            let along = q.dot(dir);
            let across = q.dot(Vec2::new(-dir.y, dir.x)).abs();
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

/// The rings turn, slowly, as habitat rings do.
pub fn spin(time: Res<Time>, mut rings: Query<(&Spin, &mut Transform)>) {
    for (spin, mut transform) in &mut rings {
        transform.rotate_local_y(spin.0 * time.delta_secs());
    }
}

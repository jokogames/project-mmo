//! The player's body, in voxels of a sixteenth of a metre: an explorer of the baroque age of
//! space, in a long navy coat with gilded buttons and epaulettes, a white cravat, a crimson sash,
//! cream breeches and black boots, a gold circlet in their hair. A head, a torso with its coat's
//! tails, two arms and two legs, each turning about its joint: walking, running and jumping are
//! animated by swinging them.
//!
//! The body faces -z; it stands on y = 0, 29 voxels (1.81 m) tall.

use bevy::prelude::*;

use crate::voxel::{Finish, Grid, VoxelMaterials, spawn_grid};

/// Metres a side of a voxel of the body.
const S: f32 = 1.0 / 16.0;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limb {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

/// How the body moves now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gait {
    Idle,
    /// Walking or running, this many metres a second.
    Moving(f32),
    Jumping,
}

struct Colors {
    coat: u8,
    gold: u8,
    linen: u8,
    sash: u8,
    breeches: u8,
    boots: u8,
    skin: u8,
    hair: u8,
    eye: u8,
}

fn colors(grid: &mut Grid) -> Colors {
    Colors {
        coat: grid.paint([0.018, 0.028, 0.1], Finish::Matte),
        gold: grid.paint([0.95, 0.62, 0.18], Finish::Metal),
        linen: grid.paint([0.85, 0.82, 0.75], Finish::Matte),
        sash: grid.paint([0.3, 0.012, 0.02], Finish::Matte),
        breeches: grid.paint([0.55, 0.5, 0.4], Finish::Matte),
        boots: grid.paint([0.02, 0.015, 0.012], Finish::Polished),
        skin: grid.paint([0.6, 0.38, 0.26], Finish::Matte),
        hair: grid.paint([0.06, 0.03, 0.015], Finish::Matte),
        eye: grid.paint([0.01, 0.01, 0.02], Finish::Polished),
    }
}

/// A part of the body: its voxels, from `lo` to `hi` (excluded) about its joint, each asked what
/// it is (`i, j, k` counted from `lo`; k = 0 is the front).
fn part(lo: IVec3, hi: IVec3, what: impl Fn(&Colors, IVec3) -> Option<u8>) -> Grid {
    let mut grid = Grid::with_origin(S, lo.as_vec3() * S);
    let c = colors(&mut grid);
    let size = hi - lo;
    for k in 0..size.z {
        for j in 0..size.y {
            for i in 0..size.x {
                let q = IVec3::new(i, j, k);
                if let Some(v) = what(&c, q) {
                    grid.set(q, v);
                }
            }
        }
    }
    grid
}

fn head() -> Grid {
    part(IVec3::new(-3, 0, -3), IVec3::new(3, 6, 3), |c, q| {
        let (i, j, k) = (q.x, q.y, q.z);
        let shell = i == 0 || i == 5 || k == 0 || k == 5 || j == 5;
        if j == 4 && shell {
            return Some(c.gold);
        }
        if j == 5 || k >= 4 || ((i == 0 || i == 5) && j >= 3) {
            return Some(c.hair);
        }
        if k == 0 && j == 3 && (i == 1 || i == 4) {
            return Some(c.eye);
        }
        Some(c.skin)
    })
}

fn torso() -> Grid {
    part(IVec3::new(-4, -5, -2), IVec3::new(4, 10, 2), |c, q| {
        let (i, j, k) = (q.x, q.y - 5, q.z);
        if j < 0 {
            // The coat's tails, open in front, round the legs.
            let around = i == 0 || i == 7 || k == 3;
            return around.then_some(if j == -5 { c.gold } else { c.coat });
        }
        if k == 0 && (3..=4).contains(&i) && j >= 7 {
            return Some(c.linen);
        }
        if j == 2 {
            return Some(if k == 0 && (3..=4).contains(&i) { c.gold } else { c.sash });
        }
        if k == 0 && (i == 2 || i == 5) && j % 2 == 1 && j < 9 {
            return Some(c.gold);
        }
        if j == 9 && (i == 0 || i == 7) {
            return Some(c.gold);
        }
        Some(c.coat)
    })
}

fn arm() -> Grid {
    part(IVec3::new(-1, -11, -1), IVec3::new(2, 1, 2), |c, q| {
        Some(match q.y {
            0..2 => c.skin,
            2 => c.gold,
            11 => c.gold,
            _ => c.coat,
        })
    })
}

fn leg() -> Grid {
    part(IVec3::new(-1, -13, -1), IVec3::new(2, 0, 2), |c, q| {
        Some(match q.y {
            0..5 => c.boots,
            5 => c.gold,
            _ => c.breeches,
        })
    })
}

/// The body, spawned under `parent`, its joints tagged with their [`Limb`].
pub fn spawn_avatar(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &VoxelMaterials,
) {
    let parts = [
        (Limb::LeftLeg, leg(), Vec3::new(-2.0, 13.0, 0.0)),
        (Limb::RightLeg, leg(), Vec3::new(1.0, 13.0, 0.0)),
        (Limb::Torso, torso(), Vec3::new(0.0, 13.0, 0.0)),
        (Limb::Head, head(), Vec3::new(0.0, 23.0, 0.0)),
        (Limb::LeftArm, arm(), Vec3::new(-6.0, 22.0, 0.0)),
        (Limb::RightArm, arm(), Vec3::new(5.0, 22.0, 0.0)),
    ];
    for (limb, grid, joint) in parts {
        parent
            .spawn((
                limb,
                Rest(joint * S),
                Transform::from_translation(joint * S),
                Visibility::default(),
            ))
            .with_children(|p| spawn_grid(p, &grid, meshes, materials));
    }
}

/// Where a joint sits when the body stands still.
#[derive(Component)]
pub struct Rest(Vec3);

/// The limbs swung by the gait: a stride's phase runs with the distance covered.
pub fn pose(
    time: &Time,
    gait: Gait,
    phase: &mut f32,
    limbs: &mut Query<(&Limb, &Rest, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let dt = time.delta_secs();
    let (swing, lean, bob) = match gait {
        Gait::Moving(speed) => {
            // A stride of about 1.4 m walking, longer running.
            *phase += dt * speed / (0.7 + speed * 0.06) * std::f32::consts::PI;
            let amp = (0.35 + speed * 0.07).min(0.95);
            let s = phase.sin() * amp;
            let run = ((speed - 3.0) / 5.0).clamp(0.0, 1.0);
            (s, 0.25 * run, (phase.sin() * 2.0).abs() * 0.03 * (0.5 + run))
        }
        _ => {
            *phase = 0.0;
            (0.0, 0.0, (t * 1.6).sin() * 0.006)
        }
    };
    let jumping = gait == Gait::Jumping;
    for (limb, rest, mut transform) in limbs.iter_mut() {
        let angle = match (limb, jumping) {
            (Limb::LeftLeg, false) => swing,
            (Limb::RightLeg, false) => -swing,
            (Limb::LeftArm, false) => -swing * 0.8 - lean * 0.6 + (t * 1.6).sin() * 0.03,
            (Limb::RightArm, false) => swing * 0.8 - lean * 0.6 - (t * 1.6).sin() * 0.03,
            (Limb::LeftLeg, true) => 0.7,
            (Limb::RightLeg, true) => -0.35,
            (Limb::LeftArm, true) | (Limb::RightArm, true) => 2.4,
            (Limb::Torso, _) | (Limb::Head, _) => -lean,
        };
        let side = match limb {
            Limb::LeftArm => Quat::from_rotation_z(-0.06),
            Limb::RightArm => Quat::from_rotation_z(0.06),
            _ => Quat::IDENTITY,
        };
        transform.rotation = Quat::from_rotation_x(angle) * side;
        // The upper body leans forward from the hips: what hangs from it moves with it.
        let hip = Vec3::new(0.0, 13.0 * S, 0.0);
        let upper = matches!(limb, Limb::Head | Limb::LeftArm | Limb::RightArm);
        let at = if upper {
            hip + Quat::from_rotation_x(-lean) * (rest.0 - hip)
        } else {
            rest.0
        };
        transform.translation = at + Vec3::Y * bob;
    }
}

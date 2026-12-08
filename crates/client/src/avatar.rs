//! The player's body: a small figure of smooth, simple shapes (capsules, spheres, a flared coat),
//! cheap to draw. An explorer of the baroque age of space, in a long navy coat with gilded buttons,
//! cuffs and epaulettes, a white cravat, a crimson sash, cream breeches and black boots, a gold
//! circlet in their hair. A head, a torso with its coat's skirt, two arms and two legs, each
//! turning about its joint: walking, running and jumping are animated by swinging them.
//!
//! On their back, in a holder of leather and brass, they carry the Compas: the small building
//! module that flies out in build mode ([`crate::compas`]).
//!
//! The body faces -z; it stands on y = 0, about 1.8 m tall.

use bevy::prelude::*;

/// The hips' height: the legs hang from them, the torso stands on them.
pub const HIP: f32 = 0.81;
/// The shoulders' height and how far apart.
const SHOULDER: Vec3 = Vec3::new(0.27, 1.37, 0.0);
/// The neck's height.
const NECK: f32 = 1.44;
/// Where the Compas sits in its holder, from the hips.
pub const COMPAS_DOCK: Vec3 = Vec3::new(0.0, 0.56, 0.25);

/// The Compas in its holder on the body's back: hidden while it flies.
#[derive(Component)]
pub struct DockedCompas;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Limb {
    Torso,
    Head,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

/// How the body moves now: on the body's root, set by whatever moves it (the player's walk,
/// or what the server says of someone else), and read by [`animate`].
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Gait {
    Idle,
    /// Walking or running, this many metres a second.
    Moving(f32),
    Jumping,
}

struct Look {
    coat: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    linen: Handle<StandardMaterial>,
    sash: Handle<StandardMaterial>,
    breeches: Handle<StandardMaterial>,
    boots: Handle<StandardMaterial>,
    skin: Handle<StandardMaterial>,
    hair: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    leather: Handle<StandardMaterial>,
    lapis: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
}

impl Look {
    fn new(materials: &mut Assets<StandardMaterial>) -> Self {
        let mut m = |r: f32, g: f32, b: f32, rough: f32, metal: f32| {
            materials.add(StandardMaterial {
                base_color: Color::srgb(r, g, b),
                perceptual_roughness: rough,
                metallic: metal,
                ..default()
            })
        };
        Self {
            coat: m(0.05, 0.08, 0.24, 0.7, 0.0),
            gold: m(0.98, 0.72, 0.3, 0.3, 0.8),
            linen: m(0.93, 0.91, 0.86, 0.8, 0.0),
            sash: m(0.55, 0.04, 0.06, 0.6, 0.0),
            breeches: m(0.8, 0.75, 0.64, 0.8, 0.0),
            boots: m(0.04, 0.03, 0.03, 0.25, 0.0),
            skin: m(0.8, 0.58, 0.45, 0.65, 0.0),
            hair: m(0.12, 0.07, 0.04, 0.8, 0.0),
            eye: m(0.02, 0.02, 0.03, 0.15, 0.0),
            leather: m(0.24, 0.12, 0.05, 0.55, 0.0),
            lapis: m(0.06, 0.14, 0.55, 0.2, 0.3),
            glow: materials.add(StandardMaterial {
                base_color: Color::BLACK,
                emissive: LinearRgba::rgb(1.0, 4.0, 6.0),
                ..default()
            }),
        }
    }
}

/// A piece of a limb: its mesh, its material, where it sits about the joint.
type Piece = (Handle<Mesh>, Handle<StandardMaterial>, Transform);

fn at(x: f32, y: f32, z: f32) -> Transform {
    Transform::from_xyz(x, y, z)
}

fn leg(meshes: &mut Assets<Mesh>, l: &Look) -> Vec<Piece> {
    vec![
        // Thigh and shin in one, the boot over the shin, the foot forward.
        (
            meshes.add(Capsule3d::new(0.075, 0.5)),
            l.breeches.clone(),
            at(0.0, -0.33, 0.0),
        ),
        (
            meshes.add(Capsule3d::new(0.085, 0.22)),
            l.boots.clone(),
            at(0.0, -0.6, 0.0),
        ),
        (
            meshes.add(Sphere::new(0.085)),
            l.boots.clone(),
            at(0.0, -0.76, -0.06).with_scale(Vec3::new(0.95, 0.55, 1.5)),
        ),
        (
            meshes.add(Torus::new(0.07, 0.1)),
            l.gold.clone(),
            at(0.0, -0.46, 0.0),
        ),
    ]
}

fn torso(meshes: &mut Assets<Mesh>, l: &Look) -> Vec<Piece> {
    let mut pieces = vec![
        // The body of the coat, a little flattened front to back.
        (
            meshes.add(Capsule3d::new(0.19, 0.3)),
            l.coat.clone(),
            at(0.0, 0.36, 0.0).with_scale(Vec3::new(1.1, 1.0, 0.8)),
        ),
        // Its skirt, flaring over the thighs, a gilded hem.
        (
            meshes.add(ConicalFrustum {
                radius_top: 0.2,
                radius_bottom: 0.29,
                height: 0.34,
            }),
            l.coat.clone(),
            at(0.0, -0.12, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.85)),
        ),
        (
            meshes.add(Torus::new(0.275, 0.3)),
            l.gold.clone(),
            at(0.0, -0.29, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.85)),
        ),
        // The sash at the waist.
        (
            meshes.add(Torus::new(0.17, 0.22)),
            l.sash.clone(),
            at(0.0, 0.1, 0.0).with_scale(Vec3::new(1.0, 1.6, 0.82)),
        ),
        // The cravat at the throat.
        (
            meshes.add(Sphere::new(0.07)),
            l.linen.clone(),
            at(0.0, 0.58, -0.12).with_scale(Vec3::new(1.0, 1.3, 0.6)),
        ),
    ];
    // The holder on the back: a case of leather, brass straps, a cradle for the Compas.
    pieces.push((
        meshes.add(Capsule3d::new(0.1, 0.16)),
        l.leather.clone(),
        at(0.0, 0.34, 0.2).with_scale(Vec3::new(1.25, 1.0, 0.6)),
    ));
    for x in [-0.11, 0.11] {
        pieces.push((
            meshes.add(Torus::new(0.18, 0.2)),
            l.gold.clone(),
            Transform::from_xyz(x, 0.42, 0.02)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(1.0, 1.0, 0.75)),
        ));
    }
    pieces.push((
        meshes.add(Torus::new(0.075, 0.095)),
        l.gold.clone(),
        at(COMPAS_DOCK.x, COMPAS_DOCK.y - 0.05, COMPAS_DOCK.z),
    ));
    // Two rows of gilded buttons.
    for x in [-0.07, 0.07] {
        for y in [0.26, 0.38, 0.5] {
            pieces.push((
                meshes.add(Sphere::new(0.018)),
                l.gold.clone(),
                at(x, y, -0.15),
            ));
        }
    }
    pieces
}

fn head(meshes: &mut Assets<Mesh>, l: &Look) -> Vec<Piece> {
    let mut pieces = vec![
        (
            meshes.add(Capsule3d::new(0.05, 0.05)),
            l.skin.clone(),
            at(0.0, 0.03, 0.0),
        ),
        (
            meshes.add(Sphere::new(0.135)),
            l.skin.clone(),
            at(0.0, 0.2, 0.0),
        ),
        // The hair, over the top and the back of the head.
        (
            meshes.add(Sphere::new(0.145)),
            l.hair.clone(),
            at(0.0, 0.235, 0.03),
        ),
        // The circlet.
        (
            meshes.add(Torus::new(0.135, 0.152)),
            l.gold.clone(),
            Transform::from_xyz(0.0, 0.27, 0.01).with_rotation(Quat::from_rotation_x(-0.2)),
        ),
    ];
    for x in [-0.045, 0.045] {
        pieces.push((
            meshes.add(Sphere::new(0.017)),
            l.eye.clone(),
            at(x, 0.21, -0.125),
        ));
    }
    pieces
}

/// The Compas: a gilded sphere, a band of lapis round it, a glowing eye, two small fins.
fn compas(meshes: &mut Assets<Mesh>, l: &Look) -> Vec<Piece> {
    let mut pieces = vec![
        (
            meshes.add(Sphere::new(0.075)),
            l.gold.clone(),
            Transform::IDENTITY,
        ),
        (
            meshes.add(Torus::new(0.07, 0.086)),
            l.lapis.clone(),
            Transform::IDENTITY,
        ),
        (
            meshes.add(Sphere::new(0.028)),
            l.glow.clone(),
            at(0.0, 0.0, 0.065),
        ),
    ];
    for x in [-1.0f32, 1.0] {
        pieces.push((
            meshes.add(Sphere::new(0.04)),
            l.lapis.clone(),
            at(x * 0.085, 0.01, 0.0).with_scale(Vec3::new(0.45, 0.25, 1.1)),
        ));
    }
    pieces
}

fn arm(meshes: &mut Assets<Mesh>, l: &Look) -> Vec<Piece> {
    vec![
        (
            meshes.add(Capsule3d::new(0.06, 0.46)),
            l.coat.clone(),
            at(0.0, -0.29, 0.0),
        ),
        (
            meshes.add(Torus::new(0.05, 0.072)),
            l.gold.clone(),
            at(0.0, -0.52, 0.0),
        ),
        (
            meshes.add(Sphere::new(0.055)),
            l.skin.clone(),
            at(0.0, -0.63, 0.0),
        ),
        // The epaulette.
        (
            meshes.add(Sphere::new(0.08)),
            l.gold.clone(),
            at(0.0, 0.02, 0.0).with_scale(Vec3::new(1.25, 0.45, 1.05)),
        ),
    ]
}

/// A joint of a body, and the body's root (the entity `spawn_avatar` was given), which holds its
/// [`Gait`] and [`Stride`].
#[derive(Component)]
pub struct Part(Entity);

/// Where a body is in its stride.
#[derive(Component, Default)]
pub struct Stride(f32);

/// The body, spawned under `parent` (which should carry a [`Gait`] and a [`Stride`]), its joints
/// tagged with their [`Limb`]. `own`: the player's own body, whose Compas flies out in build mode
/// (another's stays in its holder).
pub fn spawn_avatar(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    own: bool,
) {
    let root = parent.target_entity();
    let look = Look::new(materials);
    let parts = [
        (Limb::LeftLeg, leg(meshes, &look), Vec3::new(-0.1, HIP, 0.0)),
        (Limb::RightLeg, leg(meshes, &look), Vec3::new(0.1, HIP, 0.0)),
        (Limb::Torso, torso(meshes, &look), Vec3::new(0.0, HIP, 0.0)),
        (Limb::Head, head(meshes, &look), Vec3::new(0.0, NECK, 0.0)),
        (
            Limb::LeftArm,
            arm(meshes, &look),
            SHOULDER * Vec3::new(-1.0, 1.0, 1.0),
        ),
        (Limb::RightArm, arm(meshes, &look), SHOULDER),
    ];
    let mut module = Some(compas(meshes, &look));
    for (limb, pieces, joint) in parts {
        parent
            .spawn((
                limb,
                Part(root),
                Rest(joint),
                Transform::from_translation(joint),
                Visibility::default(),
            ))
            .with_children(|p| {
                for (mesh, material, transform) in pieces {
                    p.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
                if limb == Limb::Torso
                    && let Some(module) = module.take()
                {
                    // Its eye looks back, out of the holder.
                    let mut holder = p.spawn((
                        Transform::from_translation(COMPAS_DOCK),
                        Visibility::default(),
                    ));
                    if own {
                        holder.insert(DockedCompas);
                    }
                    holder.with_children(|c| {
                        for (mesh, material, transform) in module {
                            c.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                        }
                    });
                }
            });
    }
}

/// Where a joint sits when the body stands still.
#[derive(Component)]
pub struct Rest(Vec3);

/// Every body's limbs, swung by its gait: a stride's phase runs with the distance covered.
pub fn animate(
    time: Res<Time>,
    mut bodies: Query<(Entity, &Gait, &mut Stride)>,
    mut limbs: Query<(&Part, &Limb, &Rest, &mut Transform)>,
) {
    let poses: std::collections::HashMap<Entity, Pose> = bodies
        .iter_mut()
        .map(|(entity, gait, mut stride)| (entity, Pose::of(&time, *gait, &mut stride.0)))
        .collect();
    for (part, limb, rest, mut transform) in &mut limbs {
        if let Some(pose) = poses.get(&part.0) {
            pose.place(*limb, rest, &mut transform);
        }
    }
}

/// How a body is held this frame.
struct Pose {
    t: f32,
    swing: f32,
    lean: f32,
    bob: f32,
    jumping: bool,
}

impl Pose {
    fn of(time: &Time, gait: Gait, phase: &mut f32) -> Self {
        let t = time.elapsed_secs();
        let dt = time.delta_secs();
        let (swing, lean, bob) = match gait {
            Gait::Moving(speed) => {
                // A stride of about 1.4 m walking, longer running.
                *phase += dt * speed / (0.7 + speed * 0.06) * std::f32::consts::PI;
                let amp = (0.35 + speed * 0.07).min(0.95);
                let s = phase.sin() * amp;
                let run = ((speed - 3.0) / 5.0).clamp(0.0, 1.0);
                (
                    s,
                    0.25 * run,
                    (phase.sin() * 2.0).abs() * 0.03 * (0.5 + run),
                )
            }
            _ => {
                *phase = 0.0;
                (0.0, 0.0, (t * 1.6).sin() * 0.006)
            }
        };
        Self {
            t,
            swing,
            lean,
            bob,
            jumping: gait == Gait::Jumping,
        }
    }

    fn place(&self, limb: Limb, rest: &Rest, transform: &mut Transform) {
        let Self {
            t,
            swing,
            lean,
            bob,
            jumping,
        } = *self;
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
        let hip = Vec3::new(0.0, HIP, 0.0);
        let upper = matches!(limb, Limb::Head | Limb::LeftArm | Limb::RightArm);
        let at = if upper {
            hip + Quat::from_rotation_x(-lean) * (rest.0 - hip)
        } else {
            rest.0
        };
        transform.translation = at + Vec3::Y * bob;
    }
}

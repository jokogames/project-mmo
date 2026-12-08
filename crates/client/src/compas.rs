//! Build mode. Every character carries the Compas on their back, in its holder: a small building
//! module. With B it flies out and the player *is* the Compas: seen from it, flying freely
//! (through walls too, to make building easy), they aim at a voxel and take it off or set one
//! against it. B again and the Compas is back in its holder.
//!
//! Stations and ships are only changed by players this way. Each change is sent to the server,
//! kept there and passed on to everyone aboard ([`RemoteEdits`]).

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use mmo_protocol::{ClientMessage, VoxelEdit};

use crate::avatar::{COMPAS_DOCK, DockedCompas, HIP};
use crate::net::Connection;
use crate::player::{CameraRig, Player};
use crate::station::{Insides, Station};
use crate::voxel::{AIR, Voxel, VoxelBody};
use crate::{InGame, Screen};

/// Metres a second, and holding Shift.
const SPEED: f32 = 5.0;
const FAST: f32 = 20.0;
/// How far the Compas reaches to place or take off a voxel, in metres.
const REACH: f32 = 10.0;
/// How far it may fly from the body.
const LEASH: f32 = 600.0;
/// How many changes can be undone.
const UNDO: usize = 1000;

pub struct CompasPlugin;

impl Plugin for CompasPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RemoteEdits>()
            .add_systems(
                OnEnter(Screen::Playing),
                (
                    start,
                    spawn_hud,
                    spawn_cursor.after(crate::station::spawn_station),
                ),
            )
            .add_systems(
                Update,
                (toggle, fly, aim, act, apply_remote, show_hud, show_cursor)
                    .chain()
                    .run_if(in_state(Screen::Playing)),
            );
    }
}

/// The Compas: in its holder or flying, where, and what it holds.
#[derive(Resource)]
pub struct Compas {
    pub active: bool,
    /// Where it flies, in the station's frame.
    pub at: Vec3,
    /// The paint it sets.
    paint: Voxel,
    /// The voxel aimed at and the face of it the aim meets.
    target: Option<(IVec3, IVec3)>,
    /// The changes made, to undo them: where, and what was there.
    undo: Vec<(IVec3, Voxel)>,
}

impl Compas {
    /// Out of the holder, at once, there (for the capture scenarios).
    pub fn fly_out(&mut self, at: Vec3) {
        self.active = true;
        self.at = at;
    }
}

/// Changes to the station made by others, waiting to be applied.
#[derive(Resource, Default)]
pub struct RemoteEdits(pub Vec<VoxelEdit>);

/// Whether the player is the Compas now.
pub fn building(compas: Option<Res<Compas>>) -> bool {
    compas.is_some_and(|c| c.active)
}

fn start(mut commands: Commands) {
    commands.insert_resource(Compas {
        active: false,
        at: Vec3::ZERO,
        paint: 1,
        target: None,
        undo: Vec::new(),
    });
}

fn look_of(rig: &CameraRig) -> Quat {
    Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(rig.pitch)
}

/// B: out of the holder, or back into it.
fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut compas: ResMut<Compas>,
    players: Query<(&Player, &Transform)>,
    mut docked: Query<&mut Visibility, With<DockedCompas>>,
) {
    if !keys.just_pressed(KeyCode::KeyB) {
        return;
    }
    let Ok((player, body)) = players.single() else {
        return;
    };
    compas.active = !compas.active;
    if compas.active {
        compas.at =
            body.translation + Vec3::Y * HIP + Quat::from_rotation_y(player.heading) * COMPAS_DOCK;
    }
    compas.target = None;
    for mut visibility in &mut docked {
        *visibility = if compas.active {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

/// Flying: ZQSD along the view, Space up, Ctrl or C down, Shift faster.
fn fly(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    rig: Res<CameraRig>,
    mut compas: ResMut<Compas>,
    players: Query<&Transform, With<Player>>,
) {
    if !compas.active {
        return;
    }
    let look = look_of(&rig);
    let mut wish = Vec3::ZERO;
    if keys.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        wish += look * Vec3::NEG_Z;
    }
    if keys.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        wish -= look * Vec3::NEG_Z;
    }
    if keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        wish -= look * Vec3::X;
    }
    if keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        wish += look * Vec3::X;
    }
    if keys.pressed(KeyCode::Space) {
        wish += Vec3::Y;
    }
    if keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight, KeyCode::KeyC]) {
        wish -= Vec3::Y;
    }
    let speed = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        FAST
    } else {
        SPEED
    };
    let mut at = compas.at + wish.normalize_or_zero() * speed * time.delta_secs().min(0.05);
    if let Ok(body) = players.single() {
        let from = body.translation + Vec3::Y * HIP;
        let off = at - from;
        if off.length() > LEASH {
            at = from + off.normalize() * LEASH;
        }
    }
    compas.at = at;
}

/// What the Compas aims at: straight ahead of it.
fn aim(rig: Res<CameraRig>, mut compas: ResMut<Compas>, bodies: Query<&VoxelBody, With<Insides>>) {
    if !compas.active {
        return;
    }
    let Ok(body) = bodies.single() else {
        return;
    };
    compas.target = body
        .grid
        .raycast(compas.at, look_of(&rig) * Vec3::NEG_Z, REACH);
}

/// Left click takes the voxel aimed at off, right click sets one against it, the middle button
/// takes its paint, the wheel goes through the paints, Backspace undoes.
#[allow(clippy::too_many_arguments)]
fn act(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    scroll: Res<AccumulatedMouseScroll>,
    windows: Query<&CursorOptions, With<PrimaryWindow>>,
    connection: Option<Res<Connection>>,
    mut compas: ResMut<Compas>,
    mut bodies: Query<&mut VoxelBody, With<Insides>>,
    mut was_held: Local<bool>,
) {
    let held = windows
        .single()
        .is_ok_and(|c| c.grab_mode == CursorGrabMode::Locked);
    // The click that takes the mouse is only that.
    let ready = held && *was_held;
    *was_held = held;
    if !compas.active {
        return;
    }
    let Ok(mut body) = bodies.single_mut() else {
        return;
    };
    let count = body.grid.paint_count() as i32 - 1;
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if lines.abs() > 0.01 && count > 0 {
        let step = -lines.signum() as i32;
        compas.paint = ((compas.paint as i32 - 1 + step).rem_euclid(count) + 1) as Voxel;
    }
    if !ready {
        return;
    }
    let mut change = |compas: &mut Compas, at: IVec3, voxel: Voxel, undoing: bool| {
        let before = body.grid.get(at);
        if before == voxel {
            return;
        }
        body.set(at, voxel);
        if !undoing {
            compas.undo.push((at, before));
            if compas.undo.len() > UNDO {
                compas.undo.remove(0);
            }
        }
        if let Some(connection) = &connection {
            connection.send(ClientMessage::Edit {
                edit: VoxelEdit {
                    at: at.to_array(),
                    voxel,
                },
            });
        }
    };
    if keys.just_pressed(KeyCode::Backspace)
        && let Some((at, voxel)) = compas.undo.pop()
    {
        change(&mut compas, at, voxel, true);
    }
    let Some((cell, normal)) = compas.target else {
        return;
    };
    if buttons.just_pressed(MouseButton::Left) {
        change(&mut compas, cell, AIR, false);
    } else if buttons.just_pressed(MouseButton::Right) && normal != IVec3::ZERO {
        let paint = compas.paint;
        change(&mut compas, cell + normal, paint, false);
    }
    if buttons.just_pressed(MouseButton::Middle) {
        let paint = body.grid.get(cell);
        if paint != AIR {
            compas.paint = paint;
        }
    }
}

/// Others' changes, as the server passes them on.
fn apply_remote(mut remote: ResMut<RemoteEdits>, mut bodies: Query<&mut VoxelBody, With<Insides>>) {
    let Ok(mut body) = bodies.single_mut() else {
        return;
    };
    for edit in remote.0.drain(..) {
        if (edit.voxel as usize) < body.grid.paint_count() {
            body.set(IVec3::from_array(edit.at), edit.voxel);
        }
    }
}

/// The box round the voxel aimed at, and the one where a new voxel would go.
#[derive(Component)]
struct AimBox;
#[derive(Component)]
struct PlaceBox;

/// The two boxes of the aim, hanging from the station, hidden until there is something to aim at.
fn spawn_cursor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    stations: Query<Entity, With<Station>>,
) {
    let Ok(station) = stations.single() else {
        return;
    };
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let glass = |materials: &mut Assets<StandardMaterial>, color: Color| {
        materials.add(StandardMaterial {
            base_color: color,
            alpha_mode: AlphaMode::Add,
            unlit: true,
            ..default()
        })
    };
    commands.spawn((
        AimBox,
        Mesh3d(cube.clone()),
        MeshMaterial3d(glass(&mut materials, Color::srgba(1.0, 0.9, 0.6, 0.35))),
        Transform::default(),
        Visibility::Hidden,
        ChildOf(station),
    ));
    commands.spawn((
        PlaceBox,
        Mesh3d(cube),
        MeshMaterial3d(glass(&mut materials, Color::srgba(1.0, 1.0, 1.0, 0.5))),
        Transform::default(),
        Visibility::Hidden,
        ChildOf(station),
    ));
}

/// The voxel aimed at, lit up; where a new one would go, in its paint.
#[allow(clippy::type_complexity)]
fn show_cursor(
    compas: Res<Compas>,
    bodies: Query<&VoxelBody, With<Insides>>,
    mut aims: Query<(&mut Transform, &mut Visibility), (With<AimBox>, Without<PlaceBox>)>,
    mut places: Query<
        (
            &mut Transform,
            &mut Visibility,
            &MeshMaterial3d<StandardMaterial>,
        ),
        With<PlaceBox>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(body), Ok((mut aim, mut aim_seen)), Ok((mut place, mut place_seen, material))) =
        (bodies.single(), aims.single_mut(), places.single_mut())
    else {
        return;
    };
    let target = compas.target.filter(|_| compas.active);
    let grid = &body.grid;
    let center = |c: IVec3| grid.origin + (c.as_vec3() + 0.5) * grid.scale;
    match target {
        Some((cell, normal)) => {
            *aim = Transform::from_translation(center(cell))
                .with_scale(Vec3::splat(grid.scale * 1.06));
            aim_seen.set_if_neq(Visibility::Inherited);
            if normal != IVec3::ZERO {
                *place = Transform::from_translation(center(cell + normal))
                    .with_scale(Vec3::splat(grid.scale * 0.9));
                place_seen.set_if_neq(Visibility::Inherited);
                let [r, g, b, _] = grid.color(compas.paint);
                if let Some(mut m) = materials.get_mut(&material.0) {
                    m.base_color = Color::linear_rgba(r.min(1.0), g.min(1.0), b.min(1.0), 0.6);
                }
            } else {
                place_seen.set_if_neq(Visibility::Hidden);
            }
        }
        None => {
            aim_seen.set_if_neq(Visibility::Hidden);
            place_seen.set_if_neq(Visibility::Hidden);
        }
    }
}

#[derive(Component)]
struct BuildHud;
#[derive(Component)]
struct Swatch;

fn spawn_hud(mut commands: Commands) {
    let text = |value: &str, size: f32| {
        (
            Text::new(value),
            TextFont::from_font_size(size),
            TextColor(Color::srgb(0.95, 0.9, 0.8)),
            TextShadow::default(),
        )
    };
    // The aim, in the middle.
    commands.spawn((
        InGame,
        BuildHud,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![text("+", 26.0)],
    ));
    // At the top: the mode, the paint, the keys.
    commands.spawn((
        InGame,
        BuildHud,
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            top: Val::Px(96.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        },
        children![
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                children![
                    text("Mode construction  ·  le Compas", 18.0),
                    (
                        Swatch,
                        Node {
                            width: Val::Px(22.0),
                            height: Val::Px(22.0),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BorderColor::all(Color::srgb(0.95, 0.75, 0.35)),
                        BackgroundColor(Color::WHITE),
                    ),
                ],
            ),
            text(
                "clic gauche retirer   ·   clic droit poser   ·   molette matière   ·   clic milieu prendre la matière visée   ·   Retour arrière annuler",
                12.0,
            ),
            text(
                "ZQSD voler   ·   Espace monter   ·   Ctrl ou C descendre   ·   Maj vite   ·   B ranger le Compas",
                12.0,
            ),
        ],
    ));
}

fn show_hud(
    compas: Res<Compas>,
    bodies: Query<&VoxelBody, With<Insides>>,
    mut huds: Query<&mut Visibility, With<BuildHud>>,
    mut swatches: Query<&mut BackgroundColor, With<Swatch>>,
) {
    let wanted = if compas.active {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut huds {
        visibility.set_if_neq(wanted);
    }
    if let (true, Ok(body)) = (compas.active, bodies.single()) {
        let [r, g, b, _] = body.grid.color(compas.paint);
        for mut swatch in &mut swatches {
            swatch.0 = Color::linear_rgb(r.min(1.0), g.min(1.0), b.min(1.0));
        }
    }
}

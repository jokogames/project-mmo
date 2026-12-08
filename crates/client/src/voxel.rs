//! Voxels: everything built aboard is made of cubes on a grid. A [`Grid`] holds them sparsely, in
//! chunks of 16³, each voxel an index into the grid's palette of [`Paint`]s; [`Grid::meshes`]
//! turns them into meshes, face by face where they meet air, merged into the largest rectangles
//! that share a paint and a shading (greedy meshing), darkened in the corners (ambient occlusion
//! baked into the vertex colours).
//!
//! A grid has its own size of voxel: a quarter of a metre aboard, a sixteenth for a person, metres
//! for the giant station seen from afar.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

/// A chunk is this many voxels a side.
const CHUNK: i32 = 16;
const CHUNK_VOLUME: usize = (CHUNK * CHUNK * CHUNK) as usize;
/// Meshes are cut in regions of this many chunks a side, so what is off screen is not drawn.
const REGION: i32 = 4;

/// How a voxel is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Finish {
    /// Stucco, fabric, wood, leaves: rough.
    Matte,
    /// Marble, lacquer: smooth and shining.
    Polished,
    /// Gold, bronze.
    Metal,
    /// Lights, screens, windows: unlit, bright enough for the bloom.
    Glow,
    /// Stained glass: see-through, faintly lit.
    Glass,
}

pub const FINISHES: [Finish; 5] = [
    Finish::Matte,
    Finish::Polished,
    Finish::Metal,
    Finish::Glow,
    Finish::Glass,
];

/// A voxel's paint: its colour (linear, alpha for glass) and its finish.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Paint {
    pub color: [f32; 4],
    pub finish: Finish,
}

/// A voxel: an index into its grid's palette; 0 is air.
pub type Voxel = u8;
pub const AIR: Voxel = 0;

pub struct Grid {
    /// Metres a side of a voxel.
    pub scale: f32,
    /// Where voxel (0, 0, 0)'s lowest corner is, in metres.
    pub origin: Vec3,
    palette: Vec<Paint>,
    chunks: HashMap<IVec3, Box<[Voxel; CHUNK_VOLUME]>>,
}

fn split(p: IVec3) -> (IVec3, usize) {
    let chunk = p.div_euclid(IVec3::splat(CHUNK));
    let l = p.rem_euclid(IVec3::splat(CHUNK));
    (chunk, (l.x + CHUNK * (l.y + CHUNK * l.z)) as usize)
}

impl Grid {
    pub fn new(scale: f32) -> Self {
        Self::with_origin(scale, Vec3::ZERO)
    }

    pub fn with_origin(scale: f32, origin: Vec3) -> Self {
        Self {
            scale,
            origin,
            palette: vec![Paint {
                color: [0.0; 4],
                finish: Finish::Matte,
            }],
            chunks: HashMap::new(),
        }
    }

    /// The voxel of this paint (the same one each time it is asked for).
    pub fn paint(&mut self, color: [f32; 3], finish: Finish) -> Voxel {
        self.paint_rgba([color[0], color[1], color[2], 1.0], finish)
    }

    pub fn paint_rgba(&mut self, color: [f32; 4], finish: Finish) -> Voxel {
        let paint = Paint { color, finish };
        if let Some(i) = self.palette.iter().skip(1).position(|p| *p == paint) {
            return (i + 1) as Voxel;
        }
        assert!(self.palette.len() < 256, "a grid's palette holds 255 paints");
        self.palette.push(paint);
        (self.palette.len() - 1) as Voxel
    }

    pub fn finish(&self, voxel: Voxel) -> Finish {
        self.palette[voxel as usize].finish
    }

    #[cfg(test)]
    pub fn get(&self, p: IVec3) -> Voxel {
        let (chunk, i) = split(p);
        self.chunks.get(&chunk).map_or(AIR, |c| c[i])
    }

    pub fn set(&mut self, p: IVec3, voxel: Voxel) {
        let (chunk, i) = split(p);
        if voxel == AIR {
            if let Some(c) = self.chunks.get_mut(&chunk) {
                c[i] = AIR;
            }
            return;
        }
        self.chunks
            .entry(chunk)
            .or_insert_with(|| Box::new([AIR; CHUNK_VOLUME]))[i] = voxel;
    }

    /// A voxel's centre, in metres.
    pub fn center(&self, p: IVec3) -> Vec3 {
        self.origin + (p.as_vec3() + 0.5) * self.scale
    }

    /// Every voxel whose centre lies in the box between two corners (metres) set to `voxel`.
    pub fn fill(&mut self, min: Vec3, max: Vec3, voxel: Voxel) {
        self.shape(min, max, |_| Some(voxel));
    }

    /// Every voxel whose centre lies in the box between two corners (metres) asked what it is
    /// (from its centre): `Some` sets it (to air too), `None` leaves it as it is.
    pub fn shape(&mut self, min: Vec3, max: Vec3, mut what: impl FnMut(Vec3) -> Option<Voxel>) {
        let lo = ((min - self.origin) / self.scale - 0.5).ceil().as_ivec3();
        let hi = ((max - self.origin) / self.scale - 0.5).floor().as_ivec3();
        for z in lo.z..=hi.z {
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    let p = IVec3::new(x, y, z);
                    if let Some(v) = what(self.center(p)) {
                        self.set(p, v);
                    }
                }
            }
        }
    }

    /// The meshes, one per region and finish, in the grid's frame (metres).
    pub fn meshes(&self) -> Vec<(Finish, Mesh)> {
        let mut regions: HashMap<IVec3, HashMap<Finish, Faces>> = HashMap::new();
        for (&key, chunk) in &self.chunks {
            if chunk.iter().all(|v| *v == AIR) {
                continue;
            }
            let padded = self.padded(key, chunk);
            let region = key.div_euclid(IVec3::splat(REGION));
            self.mesh_chunk(key, &padded, regions.entry(region).or_default());
        }
        regions
            .into_values()
            .flatten()
            .filter(|(_, faces)| !faces.indices.is_empty())
            .map(|(finish, faces)| (finish, faces.build()))
            .collect()
    }

    /// A chunk with a voxel of its neighbours' all round.
    fn padded(&self, key: IVec3, chunk: &[Voxel; CHUNK_VOLUME]) -> Vec<Voxel> {
        const P: i32 = CHUNK + 2;
        let mut out = vec![AIR; (P * P * P) as usize];
        let mut near: HashMap<IVec3, Option<&[Voxel; CHUNK_VOLUME]>> = HashMap::new();
        for z in -1..=CHUNK {
            for y in -1..=CHUNK {
                for x in -1..=CHUNK {
                    let inside = (0..CHUNK).contains(&x)
                        && (0..CHUNK).contains(&y)
                        && (0..CHUNK).contains(&z);
                    let v = if inside {
                        chunk[(x + CHUNK * (y + CHUNK * z)) as usize]
                    } else {
                        let p = key * CHUNK + IVec3::new(x, y, z);
                        let (other, i) = split(p);
                        near.entry(other)
                            .or_insert_with(|| self.chunks.get(&other).map(|b| &**b))
                            .map_or(AIR, |c| c[i])
                    };
                    out[((x + 1) + P * ((y + 1) + P * (z + 1))) as usize] = v;
                }
            }
        }
        out
    }

    fn mesh_chunk(&self, key: IVec3, padded: &[Voxel], out: &mut HashMap<Finish, Faces>) {
        const P: i32 = CHUNK + 2;
        let at = |p: IVec3| padded[((p.x + 1) + P * ((p.y + 1) + P * (p.z + 1))) as usize];
        let solid = |v: Voxel| v != AIR && self.finish(v) != Finish::Glass;
        // Each of the six directions: the axis it is along, its sign.
        for axis in 0..3 {
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            for positive in [false, true] {
                let mut normal = IVec3::ZERO;
                normal[axis] = if positive { 1 } else { -1 };
                for d in 0..CHUNK {
                    // The faces of this slice: their voxel and their four corners' shading.
                    let mut mask: Vec<Option<(Voxel, [u8; 4])>> =
                        vec![None; (CHUNK * CHUNK) as usize];
                    for j in 0..CHUNK {
                        for i in 0..CHUNK {
                            let mut p = IVec3::ZERO;
                            p[axis] = d;
                            p[u] = i;
                            p[v] = j;
                            let here = at(p);
                            if here == AIR {
                                continue;
                            }
                            let there = at(p + normal);
                            let glass = self.finish(here) == Finish::Glass;
                            let hidden = if glass { there != AIR } else { solid(there) };
                            if hidden {
                                continue;
                            }
                            // Ambient occlusion at the face's corners, from the voxels in front.
                            let front = p + normal;
                            let mut eu = IVec3::ZERO;
                            eu[u] = 1;
                            let mut ev = IVec3::ZERO;
                            ev[v] = 1;
                            let mut ao = [3u8; 4];
                            if self.finish(here) != Finish::Glow && !glass {
                                for (k, (su, sv)) in
                                    [(-1, -1), (1, -1), (1, 1), (-1, 1)].into_iter().enumerate()
                                {
                                    let s1 = solid(at(front + eu * su));
                                    let s2 = solid(at(front + ev * sv));
                                    let c = solid(at(front + eu * su + ev * sv));
                                    ao[k] = if s1 && s2 {
                                        0
                                    } else {
                                        3 - (s1 as u8 + s2 as u8 + c as u8)
                                    };
                                }
                            }
                            mask[(i + j * CHUNK) as usize] = Some((here, ao));
                        }
                    }
                    // Greedy: the widest run, then as many rows of it as match.
                    for j in 0..CHUNK {
                        let mut i = 0;
                        while i < CHUNK {
                            let Some(face) = mask[(i + j * CHUNK) as usize] else {
                                i += 1;
                                continue;
                            };
                            let mut w = 1;
                            while i + w < CHUNK && mask[(i + w + j * CHUNK) as usize] == Some(face)
                            {
                                w += 1;
                            }
                            let mut h = 1;
                            'rows: while j + h < CHUNK {
                                for k in 0..w {
                                    if mask[(i + k + (j + h) * CHUNK) as usize] != Some(face) {
                                        break 'rows;
                                    }
                                }
                                h += 1;
                            }
                            for jj in 0..h {
                                for k in 0..w {
                                    mask[(i + k + (j + jj) * CHUNK) as usize] = None;
                                }
                            }
                            // The quad's corners, in voxels from the grid's origin.
                            let mut base = key * CHUNK;
                            base[axis] += d + positive as i32;
                            base[u] += i;
                            base[v] += j;
                            let mut du = Vec3::ZERO;
                            du[u] = w as f32;
                            let mut dv = Vec3::ZERO;
                            dv[v] = h as f32;
                            let b = base.as_vec3();
                            let corners = [b, b + du, b + du + dv, b + dv];
                            let paint = self.palette[face.0 as usize];
                            out.entry(paint.finish).or_default().quad(
                                corners.map(|c| self.origin + c * self.scale),
                                normal.as_vec3(),
                                paint.color,
                                face.1,
                                positive,
                            );
                            i += w;
                        }
                    }
                }
            }
        }
    }
}

/// How dark each level of ambient occlusion makes a corner.
const SHADE: [f32; 4] = [0.42, 0.62, 0.8, 1.0];

#[derive(Default)]
struct Faces {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Faces {
    /// A face through its corners (in the order u, u+w, u+w+v, v), facing `normal`.
    fn quad(&mut self, corners: [Vec3; 4], normal: Vec3, color: [f32; 4], ao: [u8; 4], positive: bool) {
        let first = self.positions.len() as u32;
        for (c, a) in corners.iter().zip(ao) {
            self.positions.push(c.to_array());
            self.normals.push(normal.to_array());
            let k = SHADE[a as usize];
            self.colors
                .push([color[0] * k, color[1] * k, color[2] * k, color[3]]);
        }
        // Counter-clockwise seen from the side the face looks to; split along the diagonal that
        // keeps the shading even.
        let flip = ao[0] as u32 + ao[2] as u32 > ao[1] as u32 + ao[3] as u32;
        let order: [u32; 6] = match (positive, flip) {
            (true, false) => [0, 1, 2, 0, 2, 3],
            (true, true) => [1, 2, 3, 1, 3, 0],
            (false, false) => [0, 2, 1, 0, 3, 2],
            (false, true) => [1, 3, 2, 1, 0, 3],
        };
        self.indices.extend(order.iter().map(|k| first + k));
    }

    fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// The materials voxels are drawn with, one per finish: white, the colour is in the vertices.
#[derive(Resource, Clone)]
pub struct VoxelMaterials(HashMap<Finish, Handle<StandardMaterial>>);

impl VoxelMaterials {
    pub fn get(&self, finish: Finish) -> Handle<StandardMaterial> {
        self.0[&finish].clone()
    }
}

pub struct VoxelPlugin;

impl Plugin for VoxelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, make_materials);
    }
}

fn make_materials(mut commands: Commands, mut materials: ResMut<Assets<StandardMaterial>>) {
    let mut handles = HashMap::new();
    for finish in FINISHES {
        let material = match finish {
            Finish::Matte => StandardMaterial {
                perceptual_roughness: 0.85,
                ..default()
            },
            Finish::Polished => StandardMaterial {
                perceptual_roughness: 0.22,
                reflectance: 0.6,
                ..default()
            },
            Finish::Metal => StandardMaterial {
                perceptual_roughness: 0.32,
                metallic: 0.55,
                reflectance: 0.8,
                ..default()
            },
            Finish::Glow => StandardMaterial {
                unlit: true,
                ..default()
            },
            Finish::Glass => StandardMaterial {
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            },
        };
        handles.insert(finish, materials.add(material));
    }
    commands.insert_resource(VoxelMaterials(handles));
}

/// A grid's meshes, spawned as children of whatever `parent` spawns under.
pub fn spawn_grid(
    parent: &mut ChildSpawnerCommands,
    grid: &Grid,
    meshes: &mut Assets<Mesh>,
    materials: &VoxelMaterials,
) {
    for (finish, mesh) in grid.meshes() {
        parent.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(materials.get(finish))));
    }
}

/// A small hash of a voxel's place, for scattering colours.
pub fn hash(p: IVec3, seed: u32) -> u32 {
    let mut h = (p.x as u32).wrapping_mul(0x8da6_b343)
        ^ (p.y as u32).wrapping_mul(0xd816_3841)
        ^ (p.z as u32).wrapping_mul(0xcb1a_b31f)
        ^ seed.wrapping_mul(0x9e37_79b9);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^ (h >> 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_are_drawn_where_voxels_meet_air_and_merged() {
        let mut grid = Grid::new(1.0);
        let stone = grid.paint([0.5, 0.5, 0.5], Finish::Matte);
        grid.set(IVec3::ZERO, stone);
        let count = |grid: &Grid| {
            grid.meshes()
                .iter()
                .map(|(_, m)| m.indices().unwrap().len() / 6)
                .sum::<usize>()
        };
        assert_eq!(count(&grid), 6);
        // Beside it in the same chunk: one long box, its faces merged.
        grid.set(IVec3::new(1, 0, 0), stone);
        assert_eq!(count(&grid), 6);
        // Across a chunk's border: drawn apart, but the faces where they touch are hidden.
        grid.set(IVec3::new(-1, 0, 0), stone);
        assert_eq!(count(&grid), 5 + 5);
    }

    #[test]
    fn faces_look_outward() {
        let mut grid = Grid::new(1.0);
        let stone = grid.paint([0.5, 0.5, 0.5], Finish::Matte);
        grid.set(IVec3::ZERO, stone);
        for (_, mesh) in grid.meshes() {
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) =
                mesh.attribute(Mesh::ATTRIBUTE_POSITION)
            else {
                panic!()
            };
            let Some(bevy::mesh::VertexAttributeValues::Float32x3(n)) =
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
            else {
                panic!()
            };
            for t in mesh.indices().unwrap().iter().collect::<Vec<_>>().chunks(3) {
                let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p[i]));
                let normal = Vec3::from(n[t[0]]);
                assert!((b - a).cross(c - a).dot(normal) > 0.0);
            }
        }
    }

    #[test]
    fn shapes_fill_by_centres() {
        let mut grid = Grid::new(0.25);
        let stone = grid.paint([0.5, 0.5, 0.5], Finish::Matte);
        grid.fill(Vec3::ZERO, Vec3::splat(1.0), stone);
        assert_eq!(grid.get(IVec3::new(3, 3, 3)), stone);
        assert_eq!(grid.get(IVec3::new(4, 0, 0)), AIR);
        assert_eq!(grid.get(IVec3::new(-1, 0, 0)), AIR);
    }
}

use macroquad::prelude::*;

use crate::maze::grid::{CellType, MazeGrid};
use crate::maze::navigator::CELL_SIZE;

const WALL_HEIGHT: f32 = 2.0;
const CHUNK_SIZE: usize = 16;

pub struct MazeChunk {
    pub wall_mesh: Mesh,
    pub floor_mesh: Mesh,
    pub ceiling_mesh: Mesh,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
}

/// Build all maze chunks from the grid.
pub fn build_chunks(maze: &MazeGrid, wall_tex: Option<Texture2D>, floor_tex: Option<Texture2D>, ceiling_tex: Option<Texture2D>) -> Vec<MazeChunk> {
    let mut chunks = Vec::new();

    let chunks_x = (maze.width + CHUNK_SIZE - 1) / CHUNK_SIZE;
    let chunks_y = (maze.height + CHUNK_SIZE - 1) / CHUNK_SIZE;

    for cy in 0..chunks_y {
        for cx in 0..chunks_x {
            let x_min = cx * CHUNK_SIZE;
            let y_min = cy * CHUNK_SIZE;
            let x_max = (x_min + CHUNK_SIZE).min(maze.width);
            let y_max = (y_min + CHUNK_SIZE).min(maze.height);

            let chunk = build_single_chunk(maze, x_min, y_min, x_max, y_max, wall_tex.clone(), floor_tex.clone(), ceiling_tex.clone());
            chunks.push(chunk);
        }
    }

    chunks
}

/// Compute ambient occlusion for a floor/ceiling corner.
/// Checks how many of the 3 adjacent cells (orthogonal + diagonal) are walls.
/// Returns a brightness factor 0.0 (fully occluded) to 1.0 (no occlusion).
fn corner_ao(maze: &MazeGrid, gx: usize, gy: usize, dx: i32, dy: i32) -> f32 {
    let is_wall = |x: i32, y: i32| -> bool {
        if x < 0 || y < 0 || x >= maze.width as i32 || y >= maze.height as i32 {
            return true;
        }
        maze.get(x as usize, y as usize) == CellType::Wall
    };

    let side1 = is_wall(gx as i32 + dx, gy as i32) as u8;
    let side2 = is_wall(gx as i32, gy as i32 + dy) as u8;
    let corner = is_wall(gx as i32 + dx, gy as i32 + dy) as u8;

    let ao = if side1 == 1 && side2 == 1 {
        0 // Fully occluded corner
    } else {
        3 - (side1 + side2 + corner)
    };

    // Map 0..3 to brightness: 0.55, 0.7, 0.85, 1.0
    match ao {
        0 => 0.55,
        1 => 0.70,
        2 => 0.85,
        _ => 1.0,
    }
}

fn build_single_chunk(
    maze: &MazeGrid,
    x_min: usize,
    y_min: usize,
    x_max: usize,
    y_max: usize,
    wall_tex: Option<Texture2D>,
    floor_tex: Option<Texture2D>,
    ceiling_tex: Option<Texture2D>,
) -> MazeChunk {
    let mut wall_verts: Vec<Vertex> = Vec::new();
    let mut wall_indices: Vec<u16> = Vec::new();
    let mut floor_verts: Vec<Vertex> = Vec::new();
    let mut floor_indices: Vec<u16> = Vec::new();
    let mut ceil_verts: Vec<Vertex> = Vec::new();
    let mut ceil_indices: Vec<u16> = Vec::new();

    for gy in y_min..y_max {
        for gx in x_min..x_max {
            let wx = gx as f32 * CELL_SIZE;
            let wz = gy as f32 * CELL_SIZE;

            if maze.get(gx, gy) == CellType::Wall {
                // North face (gy - 1 is passage)
                if gy > 0 && maze.is_passage(gx, gy - 1) {
                    add_wall_quad(
                        &mut wall_verts,
                        &mut wall_indices,
                        vec3(wx - CELL_SIZE * 0.5, 0.0, wz - CELL_SIZE * 0.5),
                        vec3(wx + CELL_SIZE * 0.5, 0.0, wz - CELL_SIZE * 0.5),
                        WALL_HEIGHT,
                        vec3(0.0, 0.0, -1.0),
                    );
                }
                // South face (gy + 1 is passage)
                if gy + 1 < maze.height && maze.is_passage(gx, gy + 1) {
                    add_wall_quad(
                        &mut wall_verts,
                        &mut wall_indices,
                        vec3(wx + CELL_SIZE * 0.5, 0.0, wz + CELL_SIZE * 0.5),
                        vec3(wx - CELL_SIZE * 0.5, 0.0, wz + CELL_SIZE * 0.5),
                        WALL_HEIGHT,
                        vec3(0.0, 0.0, 1.0),
                    );
                }
                // West face (gx - 1 is passage)
                if gx > 0 && maze.is_passage(gx - 1, gy) {
                    add_wall_quad(
                        &mut wall_verts,
                        &mut wall_indices,
                        vec3(wx - CELL_SIZE * 0.5, 0.0, wz + CELL_SIZE * 0.5),
                        vec3(wx - CELL_SIZE * 0.5, 0.0, wz - CELL_SIZE * 0.5),
                        WALL_HEIGHT,
                        vec3(-1.0, 0.0, 0.0),
                    );
                }
                // East face (gx + 1 is passage)
                if gx + 1 < maze.width && maze.is_passage(gx + 1, gy) {
                    add_wall_quad(
                        &mut wall_verts,
                        &mut wall_indices,
                        vec3(wx + CELL_SIZE * 0.5, 0.0, wz - CELL_SIZE * 0.5),
                        vec3(wx + CELL_SIZE * 0.5, 0.0, wz + CELL_SIZE * 0.5),
                        WALL_HEIGHT,
                        vec3(1.0, 0.0, 0.0),
                    );
                }
            } else {
                // Compute per-corner AO for this passage cell
                // Corners: (-1,-1), (+1,-1), (+1,+1), (-1,+1)
                let ao_nw = corner_ao(maze, gx, gy, -1, -1);
                let ao_ne = corner_ao(maze, gx, gy, 1, -1);
                let ao_se = corner_ao(maze, gx, gy, 1, 1);
                let ao_sw = corner_ao(maze, gx, gy, -1, 1);

                add_floor_quad_ao(
                    &mut floor_verts,
                    &mut floor_indices,
                    vec3(wx, 0.0, wz),
                    [ao_nw, ao_ne, ao_se, ao_sw],
                );
                add_ceiling_quad_ao(
                    &mut ceil_verts,
                    &mut ceil_indices,
                    vec3(wx, WALL_HEIGHT, wz),
                    [ao_nw, ao_ne, ao_se, ao_sw],
                );
            }
        }
    }

    let bounds_min = vec3(
        x_min as f32 * CELL_SIZE - CELL_SIZE * 0.5,
        0.0,
        y_min as f32 * CELL_SIZE - CELL_SIZE * 0.5,
    );
    let bounds_max = vec3(
        x_max as f32 * CELL_SIZE + CELL_SIZE * 0.5,
        WALL_HEIGHT,
        y_max as f32 * CELL_SIZE + CELL_SIZE * 0.5,
    );

    MazeChunk {
        wall_mesh: Mesh {
            vertices: wall_verts,
            indices: wall_indices,
            texture: wall_tex,
        },
        floor_mesh: Mesh {
            vertices: floor_verts,
            indices: floor_indices,
            texture: floor_tex,
        },
        ceiling_mesh: Mesh {
            vertices: ceil_verts,
            indices: ceil_indices,
            texture: ceiling_tex,
        },
        bounds_min,
        bounds_max,
    }
}

/// Add a vertical wall quad with AO darkening at floor/ceiling edges.
fn add_wall_quad(
    verts: &mut Vec<Vertex>,
    indices: &mut Vec<u16>,
    left: Vec3,
    right: Vec3,
    height: f32,
    normal: Vec3,
) {
    let base = verts.len() as u16;

    let u_scale = (right - left).length() / CELL_SIZE;

    // Bottom vertices are slightly darkened (floor-wall junction AO)
    let bottom_ao: u8 = 180;
    let top_ao: u8 = 220;

    verts.push(Vertex {
        position: left,
        uv: vec2(0.0, 1.0),
        color: [bottom_ao, bottom_ao, bottom_ao, 255],
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: right,
        uv: vec2(u_scale, 1.0),
        color: [bottom_ao, bottom_ao, bottom_ao, 255],
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: right + vec3(0.0, height, 0.0),
        uv: vec2(u_scale, 0.0),
        color: [top_ao, top_ao, top_ao, 255],
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: left + vec3(0.0, height, 0.0),
        uv: vec2(0.0, 0.0),
        color: [top_ao, top_ao, top_ao, 255],
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });

    indices.push(base);
    indices.push(base + 1);
    indices.push(base + 2);
    indices.push(base);
    indices.push(base + 2);
    indices.push(base + 3);
}

fn ao_to_color(ao: f32) -> [u8; 4] {
    let v = (ao * 255.0) as u8;
    [v, v, v, 255]
}

/// Add a horizontal floor quad with per-corner AO.
fn add_floor_quad_ao(verts: &mut Vec<Vertex>, indices: &mut Vec<u16>, center: Vec3, ao: [f32; 4]) {
    let base = verts.len() as u16;
    let half = CELL_SIZE * 0.5;
    let normal = vec3(0.0, 1.0, 0.0);

    // Corners: NW, NE, SE, SW
    verts.push(Vertex {
        position: vec3(center.x - half, center.y, center.z - half),
        uv: vec2(0.0, 0.0),
        color: ao_to_color(ao[0]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x + half, center.y, center.z - half),
        uv: vec2(1.0, 0.0),
        color: ao_to_color(ao[1]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x + half, center.y, center.z + half),
        uv: vec2(1.0, 1.0),
        color: ao_to_color(ao[2]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x - half, center.y, center.z + half),
        uv: vec2(0.0, 1.0),
        color: ao_to_color(ao[3]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });

    // Use diagonal that gives best AO interpolation (flip if needed)
    if ao[0] + ao[2] > ao[1] + ao[3] {
        indices.push(base);
        indices.push(base + 1);
        indices.push(base + 2);
        indices.push(base);
        indices.push(base + 2);
        indices.push(base + 3);
    } else {
        indices.push(base + 1);
        indices.push(base + 2);
        indices.push(base + 3);
        indices.push(base + 1);
        indices.push(base + 3);
        indices.push(base);
    }
}

/// Add a horizontal ceiling quad with per-corner AO.
fn add_ceiling_quad_ao(verts: &mut Vec<Vertex>, indices: &mut Vec<u16>, center: Vec3, ao: [f32; 4]) {
    let base = verts.len() as u16;
    let half = CELL_SIZE * 0.5;
    let normal = vec3(0.0, -1.0, 0.0);

    // Reversed winding (faces downward), same AO corners
    verts.push(Vertex {
        position: vec3(center.x - half, center.y, center.z - half),
        uv: vec2(0.0, 0.0),
        color: ao_to_color(ao[0]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x - half, center.y, center.z + half),
        uv: vec2(0.0, 1.0),
        color: ao_to_color(ao[3]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x + half, center.y, center.z + half),
        uv: vec2(1.0, 1.0),
        color: ao_to_color(ao[2]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });
    verts.push(Vertex {
        position: vec3(center.x + half, center.y, center.z - half),
        uv: vec2(1.0, 0.0),
        color: ao_to_color(ao[1]),
        normal: vec4(normal.x, normal.y, normal.z, 0.0),
    });

    indices.push(base);
    indices.push(base + 1);
    indices.push(base + 2);
    indices.push(base);
    indices.push(base + 2);
    indices.push(base + 3);
}

/// Frustum check: is any part of the chunk's AABB potentially visible?
/// Tests all 4 corners of the chunk (XZ plane) so edge-adjacent chunks aren't culled.
pub fn chunk_visible(chunk: &MazeChunk, camera_pos: Vec3, camera_forward: Vec3) -> bool {
    let bmin = chunk.bounds_min;
    let bmax = chunk.bounds_max;

    // Find the closest point on the AABB to the camera
    let closest = vec3(
        camera_pos.x.clamp(bmin.x, bmax.x),
        camera_pos.y.clamp(bmin.y, bmax.y),
        camera_pos.z.clamp(bmin.z, bmax.z),
    );
    let dist = (closest - camera_pos).length();

    // Always render chunks the camera is inside of or very near
    if dist < CELL_SIZE * 2.0 {
        return true;
    }

    // Check if ANY corner of the chunk is within the view cone.
    // This ensures chunks at the camera's side are not culled.
    let forward_2d = vec3(camera_forward.x, 0.0, camera_forward.z).normalize();

    let corners = [
        vec3(bmin.x, 0.0, bmin.z),
        vec3(bmax.x, 0.0, bmin.z),
        vec3(bmin.x, 0.0, bmax.z),
        vec3(bmax.x, 0.0, bmax.z),
    ];

    for corner in &corners {
        let to_corner = *corner - camera_pos;
        let to_corner_2d = vec3(to_corner.x, 0.0, to_corner.z);
        let len = to_corner_2d.length();
        if len < 0.01 {
            return true;
        }
        let dot = forward_2d.dot(to_corner_2d / len);
        // Any corner in the ~180 degree front hemisphere means visible
        if dot > -0.3 {
            return true;
        }
    }

    false
}

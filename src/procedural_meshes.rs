use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    world_serialization::WorldAssetRoot,
};

use crate::wave_field::{ISLAND_CENTER, PIER_DECK_HEIGHT, PIER_END, fbm_2d, seabed_height, seabed_normal, value_noise_2d};

#[derive(Resource, Clone)]
pub struct ProceduralPalette {
    pub hull_steel: Handle<StandardMaterial>,
    pub hull_red_antifoul: Handle<StandardMaterial>,
    pub wet_deck_wood: Handle<StandardMaterial>,
    pub cabin_rusted_plate: Handle<StandardMaterial>,
    pub cabin_glass: Handle<StandardMaterial>,
    pub rusted_iron: Handle<StandardMaterial>,
    pub tarnished_brass: Handle<StandardMaterial>,
    pub crt_radar_screen: Handle<StandardMaterial>,
    pub sodium_lamp_glow: Handle<StandardMaterial>,
    pub nav_red_glow: Handle<StandardMaterial>,
    pub nav_green_glow: Handle<StandardMaterial>,
    pub buoy_amber_glow: Handle<StandardMaterial>,
    pub buoy_crimson_glow: Handle<StandardMaterial>,
    pub volumetric_lighthouse_beam: Handle<StandardMaterial>,
    pub volumetric_searchlight_beam: Handle<StandardMaterial>,
    pub island_terrain: Handle<StandardMaterial>,
    pub lighthouse_stone: Handle<StandardMaterial>,
    pub beacon_glow: Handle<StandardMaterial>,
    pub sailor_oilskin: Handle<StandardMaterial>,
    pub sailor_trousers: Handle<StandardMaterial>,
    pub sailor_skin: Handle<StandardMaterial>,
    pub leviathan_skin: Handle<StandardMaterial>,
    pub leviathan_eye_glow: Handle<StandardMaterial>,
    pub turtle_shell: Handle<StandardMaterial>,
    pub turtle_flipper: Handle<StandardMaterial>,
    pub fish_silver: Handle<StandardMaterial>,
    pub storm_entity_wing: Handle<StandardMaterial>,
    pub seabird_feather: Handle<StandardMaterial>,

    // Shared procedural meshes
    pub fish_mesh: Handle<Mesh>,
    pub turtle_shell_mesh: Handle<Mesh>,
    pub flipper_mesh: Handle<Mesh>,
    pub leviathan_seg_mesh: Handle<Mesh>,
    pub leviathan_head_mesh: Handle<Mesh>,
    pub volumetric_cone_mesh: Handle<Mesh>,
}

pub struct ProceduralAssetsPlugin;

impl Plugin for ProceduralAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ExternalPropsLoaded(false)).add_systems(
            Update,
            toggle_external_island_props.run_if(crate::loading::is_game_ready),
        );
    }
}

fn make_repeating_noise_image<F>(size: u32, mut pixel_fn: F) -> Image
where
    F: FnMut(Vec2) -> [u8; 4],
{
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let uv = Vec2::new(x as f32 / size as f32, y as f32 / size as f32);
            let rgba = pixel_fn(uv);
            data.extend_from_slice(&rgba);
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..default()
    });
    img
}

pub(crate) fn init_procedural_palette(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    // 1. Wet Weathered Deck Planking Texture
    let wood_tex = images.add(make_repeating_noise_image(128, |uv| {
        let planks = (uv.x * 10.0).fract();
        let seam = if planks < 0.05 || planks > 0.95 { 0.30 } else { 1.0 };
        let grain = fbm_2d(Vec2::new(uv.x * 24.0, uv.y * 95.0), 4);
        let knot = value_noise_2d(uv * 14.0);
        let lum = (0.24 + grain * 0.25 + knot * 0.08) * seam;
        [
            (lum * 225.0) as u8,
            (lum * 168.0) as u8,
            (lum * 118.0) as u8,
            255,
        ]
    }));

    // 2. Riveted Old Naval Steel Plates + Heavy Rust Streaks & Salt Corrosion
    let steel_tex = images.add(make_repeating_noise_image(128, |uv| {
        let px = (uv.x * 4.0).fract();
        let py = (uv.y * 6.0).fract();
        let plate_seam = if px < 0.035 || px > 0.965 || py < 0.04 || py > 0.96 {
            0.48
        } else {
            1.0
        };
        // Rivet heads along steel plate edges
        let rx = ((uv.x * 32.0).fract() - 0.5).abs();
        let ry = ((uv.y * 36.0).fract() - 0.5).abs();
        let near_edge = px < 0.11 || px > 0.89 || py < 0.13 || py > 0.87;
        let rivet = if near_edge && (rx * rx + ry * ry) < 0.065 {
            1.32
        } else {
            1.0
        };

        let base_n = fbm_2d(uv * 15.0, 4);
        let streak = fbm_2d(Vec2::new(uv.x * 30.0, uv.y * 4.5), 4);
        let rust = ((streak - 0.50) * 3.1).clamp(0.0, 1.0);
        let r = ((44.0 + base_n * 38.0 + rust * 118.0) * plate_seam * rivet).clamp(0.0, 255.0);
        let g = ((54.0 + base_n * 40.0 + rust * 48.0) * plate_seam * rivet).clamp(0.0, 255.0);
        let b = ((64.0 + base_n * 44.0 - rust * 20.0) * plate_seam * rivet).clamp(0.0, 255.0);
        [r as u8, g as u8, b as u8, 255]
    }));

    // 3. Granite Cliff Rock Detail Texture
    let rock_tex = images.add(make_repeating_noise_image(128, |uv| {
        let coarse = fbm_2d(uv * 12.0, 4);
        let fine = value_noise_2d(uv * 48.0);
        let strata = ((uv.y * 18.0 + coarse * 3.5).sin() * 0.5 + 0.5) * 0.18;
        let v = (0.60 + coarse * 0.32 + fine * 0.12 - strata).clamp(0.22, 1.0);
        let c = (v * 255.0) as u8;
        [c, (c as f32 * 0.98) as u8, (c as f32 * 0.95) as u8, 255]
    }));

    // 4. Glossy Wet Reptilian/Abyssal Scales for Leviathan
    let scale_tex = images.add(make_repeating_noise_image(128, |uv| {
        let su = uv.x * 22.0;
        let sv = uv.y * 18.0 + ((su.floor() as i32 & 1) as f32) * 0.5;
        let cell = Vec2::new(su.fract() - 0.5, sv.fract() - 0.5);
        let hex_d = cell.length();
        let ridge = (1.0 - hex_d * 1.65).clamp(0.15, 1.0);
        let mottling = fbm_2d(uv * 8.0, 3);
        let r = (16.0 + ridge * 28.0 + mottling * 16.0) as u8;
        let g = (30.0 + ridge * 44.0 + mottling * 22.0) as u8;
        let b = (34.0 + ridge * 42.0 + mottling * 20.0) as u8;
        [r, g, b, 255]
    }));

    // 5. Sea Turtle Scute Mosaic
    let carapace_tex = images.add(make_repeating_noise_image(128, |uv| {
        let cell = (uv * 7.0).fract() - Vec2::splat(0.5);
        let edge = (1.0 - cell.length() * 1.55).clamp(0.18, 1.0);
        let amber = fbm_2d(uv * 18.0, 3);
        let r = (38.0 + edge * (62.0 + amber * 48.0)) as u8;
        let g = (44.0 + edge * (56.0 + amber * 34.0)) as u8;
        let b = (24.0 + edge * 26.0) as u8;
        [r, g, b, 255]
    }));

    // 6. Eerie CRT Phosphor Radar Grid Texture for inside the rusted wheelhouse
    let crt_tex = images.add(make_repeating_noise_image(64, |uv| {
        let p = (uv - Vec2::splat(0.5)) * 2.0;
        let r = p.length();
        let rings = ((r * 12.0).sin().abs() > 0.92) as u8 as f32;
        let cross = (p.x.abs() < 0.03 || p.y.abs() < 0.03) as u8 as f32;
        let mask = if r < 0.94 { 1.0 } else { 0.15 };
        let g = ((28.0 + (rings * 0.65 + cross * 0.55) * 185.0) * mask).clamp(0.0, 255.0) as u8;
        [8, g, (g / 3).max(12), 255]
    }));

    let palette = ProceduralPalette {
        hull_steel: materials.add(StandardMaterial {
            base_color: Color::WHITE, // multiplied by hull vertex colors (red antifouling + dark riveted steel)
            base_color_texture: Some(steel_tex.clone()),
            metallic: 0.66,
            perceptual_roughness: 0.42,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        hull_red_antifoul: materials.add(StandardMaterial {
            base_color: Color::srgb(0.58, 0.17, 0.13),
            base_color_texture: Some(steel_tex.clone()),
            metallic: 0.38,
            perceptual_roughness: 0.48,
            ..default()
        }),
        wet_deck_wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.78, 0.70),
            base_color_texture: Some(wood_tex),
            metallic: 0.05,
            perceptual_roughness: 0.30,
            reflectance: 0.52,
            ..default()
        }),
        cabin_rusted_plate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.60, 0.61),
            base_color_texture: Some(steel_tex.clone()),
            metallic: 0.58,
            perceptual_roughness: 0.52,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        cabin_glass: materials.add(StandardMaterial {
            base_color: Color::srgba(0.14, 0.28, 0.32, 0.28),
            alpha_mode: AlphaMode::Blend,
            metallic: 0.08,
            perceptual_roughness: 0.10,
            emissive: LinearRgba::new(0.03, 0.10, 0.08, 1.0),
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        rusted_iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.54, 0.33, 0.21),
            base_color_texture: Some(steel_tex),
            metallic: 0.76,
            perceptual_roughness: 0.58,
            ..default()
        }),
        tarnished_brass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.53, 0.26),
            metallic: 0.84,
            perceptual_roughness: 0.36,
            ..default()
        }),
        crt_radar_screen: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.95, 0.58),
            base_color_texture: Some(crt_tex),
            emissive: LinearRgba::new(0.25, 2.8, 1.4, 1.0),
            perceptual_roughness: 0.15,
            ..default()
        }),
        sodium_lamp_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.78, 0.42),
            emissive: LinearRgba::new(6.5, 4.0, 1.2, 1.0),
            ..default()
        }),
        nav_red_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.18, 0.14),
            emissive: LinearRgba::new(6.0, 0.4, 0.25, 1.0),
            ..default()
        }),
        nav_green_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 1.0, 0.42),
            emissive: LinearRgba::new(0.3, 6.0, 1.4, 1.0),
            ..default()
        }),
        buoy_amber_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.74, 0.24),
            emissive: LinearRgba::new(5.4, 3.4, 0.6, 1.0),
            ..default()
        }),
        buoy_crimson_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.14, 0.18),
            emissive: LinearRgba::new(7.2, 0.35, 0.45, 1.0),
            ..default()
        }),
        volumetric_lighthouse_beam: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.85, 0.48, 0.16),
            emissive: LinearRgba::new(1.35, 0.98, 0.42, 1.0),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        volumetric_searchlight_beam: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.94, 1.0, 0.15),
            emissive: LinearRgba::new(1.10, 1.15, 1.25, 1.0),
            alpha_mode: AlphaMode::Add,
            unlit: true,
            double_sided: true,
            cull_mode: None,
            ..default()
        }),
        island_terrain: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(rock_tex.clone()),
            metallic: 0.04,
            perceptual_roughness: 0.74,
            ..default()
        }),
        lighthouse_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.76, 0.72),
            base_color_texture: Some(rock_tex),
            perceptual_roughness: 0.70,
            ..default()
        }),
        beacon_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.68),
            emissive: LinearRgba::new(9.5, 7.2, 3.4, 1.0),
            ..default()
        }),
        sailor_oilskin: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.58, 0.10),
            perceptual_roughness: 0.26,
            reflectance: 0.55,
            ..default()
        }),
        sailor_trousers: materials.add(StandardMaterial {
            base_color: Color::srgb(0.13, 0.16, 0.20),
            perceptual_roughness: 0.42,
            ..default()
        }),
        sailor_skin: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.63, 0.52),
            perceptual_roughness: 0.60,
            ..default()
        }),
        leviathan_skin: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(scale_tex),
            metallic: 0.10,
            perceptual_roughness: 0.16,
            reflectance: 0.68,
            emissive: LinearRgba::new(0.012, 0.055, 0.065, 1.0),
            ..default()
        }),
        leviathan_eye_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.65, 1.0, 0.88),
            emissive: LinearRgba::new(4.8, 9.2, 7.5, 1.0),
            ..default()
        }),
        turtle_shell: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(carapace_tex),
            perceptual_roughness: 0.24,
            ..default()
        }),
        turtle_flipper: materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.32, 0.22),
            perceptual_roughness: 0.38,
            ..default()
        }),
        fish_silver: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.74, 0.82),
            metallic: 0.72,
            perceptual_roughness: 0.20,
            ..default()
        }),
        storm_entity_wing: materials.add(StandardMaterial {
            base_color: Color::srgb(0.08, 0.10, 0.14),
            perceptual_roughness: 0.32,
            emissive: LinearRgba::new(0.03, 0.07, 0.11, 1.0),
            ..default()
        }),
        seabird_feather: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.90, 0.92),
            perceptual_roughness: 0.55,
            ..default()
        }),
        fish_mesh: meshes.add(build_pelagic_fish_mesh()),
        turtle_shell_mesh: meshes.add(build_turtle_carapace_mesh()),
        flipper_mesh: meshes.add(build_hydrofoil_flipper_mesh()),
        leviathan_seg_mesh: meshes.add(build_leviathan_segment_mesh()),
        leviathan_head_mesh: meshes.add(build_leviathan_head_mesh()),
        volumetric_cone_mesh: meshes.add(build_volumetric_beam_cone_mesh()),
    };

    commands.insert_resource(palette);
}

/// Open-ended soft additive light-beam cone oriented along `-Z` (`z = 0` apex lens -> `z = -1.0` far end, unit radius `1.0` at far end).
/// Scaled dynamically on the Lighthouse and Bow Searchlight for unmistakable atmospheric light shafts!
pub fn build_volumetric_beam_cone_mesh() -> Mesh {
    let rings = 8usize;
    let segs = 20usize;
    let mut positions = Vec::with_capacity((rings + 1) * (segs + 1));
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(rings * segs * 6);

    for r in 0..=rings {
        let t = r as f32 / rings as f32; // 0 = near lens, 1 = far end
        let z = -t;
        let radius = 0.04 + t * 0.96;
        // Smooth distance fade to zero at far tip so there is never a hard cutoff edge
        let alpha = (1.0 - t).powf(1.85) * (0.22 + 0.78 * (1.0 - (t - 0.08).max(0.0)));
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            let (sn, cs) = a.sin_cos();
            positions.push([radius * cs, radius * sn, z]);
            normals.push([cs, sn, 0.15]);
            uvs.push([s as f32 / segs as f32, t]);
            colors.push([alpha, alpha, alpha, alpha]);
        }
    }

    let row = segs + 1;
    for r in 0..rings {
        for s in 0..segs {
            let i0 = (r * row + s) as u32;
            let i1 = i0 + 1;
            let i2 = ((r + 1) * row + s) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Parametric Research/Fishing Trawler Hull Mesh (`length = 16.0m`, `beam = 5.4m`, `draft = 1.65m`).
/// Clean single-winding outward surface (zero duplicate coplanar triangles / zero Z-fighting!)
/// with two-tone naval vertex colors (red oxide antifouling below waterline + dark riveted steel & rust rub-rail above).
pub fn build_trawler_hull_mesh() -> Mesh {
    let stations: usize = 28;
    let profile_pts: usize = 14;

    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();

    let sample_hull = |s_norm: f32, p_norm: f32| -> Vec3 {
        let z = -8.2 + s_norm * 16.0;
        let bow_taper = (s_norm / 0.36).clamp(0.0, 1.0).powf(0.68);
        let stern_taper = 1.0 - ((s_norm - 0.68).max(0.0) / 0.32).powi(2) * 0.22;
        let half_beam = 2.72 * bow_taper * stern_taper;

        let sheer_y = 1.38 + (1.0 - s_norm).powf(2.4) * 1.18 + (s_norm - 0.7).max(0.0) * 0.25;
        let keel_y = -1.62 + (1.0 - (s_norm / 0.16).clamp(0.0, 1.0)) * 0.85;

        let side = p_norm.signum();
        let u = p_norm.abs();

        let bow_flare = (1.0 - s_norm).powf(1.8);
        let x = side * half_beam * (u.powf(0.62 - bow_flare * 0.12));
        let y = keel_y + (sheer_y - keel_y) * (u.powf(1.38 + bow_flare * 0.35));
        Vec3::new(x, y, z)
    };

    for si in 0..=stations {
        let s_norm = si as f32 / stations as f32;
        for pi in 0..=profile_pts {
            let p_norm = -1.0 + 2.0 * (pi as f32 / profile_pts as f32);
            let p = sample_hull(s_norm, p_norm);
            positions.push(p.to_array());
            uvs.push([s_norm * 5.0, (p_norm + 1.0) * 2.0]);

            // Two-tone weathered steel trawler paint scheme:
            // Oxide-red antifouling below y=0.05, salt-stained boot-top stripe, dark riveted gunmetal hull, rusted sheer rail
            let u_abs = p_norm.abs();
            let col = if p.y < -0.04 {
                [0.72, 0.22, 0.18, 1.0]
            } else if p.y < 0.14 {
                // Salt-crusted boot-top waterline band
                [0.74, 0.71, 0.64, 1.0]
            } else if u_abs > 0.91 {
                // Corroded rust-ochre gunwale rub-rail
                [0.72, 0.44, 0.26, 1.0]
            } else {
                // Weathered dark iron-slate topsides
                [0.52, 0.58, 0.62, 1.0]
            };
            colors.push(col);
        }
    }

    let row = profile_pts + 1;
    for si in 0..stations {
        for pi in 0..profile_pts {
            let i0 = (si * row + pi) as u32;
            let i1 = i0 + 1;
            let i2 = ((si + 1) * row + pi) as u32;
            let i3 = i2 + 1;
            // Pure outward-facing winding (double_sided StandardMaterial renders inner bulwarks cleanly without Z-fighting!)
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    // Close stern transom cap with clean outward +Z normal
    let stern_base = (stations * row) as u32;
    let stern_center_idx = positions.len() as u32;
    positions.push([0.0, 0.45, 7.8]);
    uvs.push([0.5, 0.5]);
    colors.push([0.48, 0.52, 0.56, 1.0]);
    for pi in 0..profile_pts as u32 {
        indices.extend_from_slice(&[stern_center_idx, stern_base + pi, stern_base + pi + 1]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Builds the high-detail Rocky Lighthouse Island & surrounding coastal shoals mesh.
/// Outer perimeter tapers smoothly down to `-34 m` deep below the ocean surface so edges are never exposed.
pub fn build_island_terrain_mesh() -> Mesh {
    let grid: usize = 140;
    let span: f32 = 260.0;
    let half = span * 0.5;

    let mut positions = Vec::with_capacity((grid + 1) * (grid + 1));
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(grid * grid * 6);

    for gz in 0..=grid {
        let dz = -half + (gz as f32 / grid as f32) * span;
        for gx in 0..=grid {
            let dx = -half + (gx as f32 / grid as f32) * span;
            let wx = ISLAND_CENTER.x + dx;
            let wz = ISLAND_CENTER.y + dz;
            // Smooth radial skirt sinking perimeter cleanly to -34m
            let edge_r = (dx * dx + dz * dz).sqrt() / half;
            let skirt_sink = ((edge_r - 0.72).max(0.0) / 0.28).powi(2) * 16.0;
            let wy = seabed_height(wx, wz) - skirt_sink;
            let n = seabed_normal(wx, wz);

            positions.push([wx, wy, wz]);
            normals.push(n.to_array());
            uvs.push([wx * 0.12, wz * 0.12]);

            let slope = 1.0 - n.y.clamp(0.0, 1.0);
            let col = if wy < -2.5 {
                [0.12, 0.17, 0.17, 1.0]
            } else if wy < 0.85 {
                [0.20, 0.21, 0.22, 1.0]
            } else if slope > 0.34 {
                [0.48, 0.46, 0.43, 1.0]
            } else if wy > 5.2 {
                [0.34, 0.42, 0.28, 1.0]
            } else {
                [0.44, 0.43, 0.39, 1.0]
            };
            colors.push(col);
        }
    }

    let row = grid + 1;
    for gz in 0..grid {
        for gx in 0..grid {
            let i0 = (gz * row + gx) as u32;
            let i1 = i0 + 1;
            let i2 = ((gz + 1) * row + gx) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Streamlined Pelagic Fish 3D Mesh (snout at `-Z`, forked caudal fin at `+Z`).
pub fn build_pelagic_fish_mesh() -> Mesh {
    let rings = 10;
    let segs = 10;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for r in 0..=rings {
        let t = r as f32 / rings as f32;
        let z = -0.44 + t * 0.88;
        let profile = (t * std::f32::consts::PI).sin().powf(0.68) * (1.0 - t * 0.32);
        let rx = 0.085 * profile + 0.008;
        let ry = 0.145 * profile + 0.010;
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            positions.push([rx * a.cos(), ry * a.sin(), z]);
            uvs.push([t, s as f32 / segs as f32]);
        }
    }
    let row = segs + 1;
    for r in 0..rings {
        for s in 0..segs {
            let i0 = (r * row + s) as u32;
            let i1 = i0 + 1;
            let i2 = ((r + 1) * row + s) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    let base = positions.len() as u32;
    positions.extend_from_slice(&[
        [0.0, 0.0, 0.40],
        [0.0, 0.19, 0.62],
        [0.0, 0.02, 0.50],
        [0.0, -0.19, 0.62],
        [0.0, 0.11, -0.06],
        [0.0, 0.24, 0.10],
        [0.0, 0.08, 0.18],
    ]);
    for _ in 0..7 {
        uvs.push([0.9, 0.5]);
    }
    indices.extend_from_slice(&[
        base,
        base + 1,
        base + 2,
        base,
        base + 2,
        base + 3,
        base + 4,
        base + 5,
        base + 6,
    ]);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Domed realistic Sea Turtle Carapace Mesh.
pub fn build_turtle_carapace_mesh() -> Mesh {
    let rings = 10;
    let segs = 16;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    positions.push([0.0, 0.26, 0.0]);
    uvs.push([0.5, 0.5]);

    for r in 1..=rings {
        let t = r as f32 / rings as f32;
        let elev = (1.0 - t * t).sqrt() * 0.26;
        for s in 0..segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            let z_raw = a.sin();
            let taper = 1.0 - (z_raw.max(0.0)) * 0.24;
            let x = a.cos() * 0.56 * t * taper;
            let z = z_raw * 0.72 * t;
            let rim_flare = if r == rings { 0.03 } else { 0.0 };
            positions.push([x, elev + rim_flare, z]);
            uvs.push([0.5 + x * 0.7, 0.5 + z * 0.6]);
        }
    }

    for s in 0..segs {
        let ns = (s + 1) % segs;
        indices.extend_from_slice(&[0, 1 + ns as u32, 1 + s as u32]);
    }
    for r in 1..rings {
        let r0 = 1 + (r - 1) * segs;
        let r1 = 1 + r * segs;
        for s in 0..segs {
            let ns = (s + 1) % segs;
            let i0 = (r0 + s) as u32;
            let i1 = (r0 + ns) as u32;
            let i2 = (r1 + s) as u32;
            let i3 = (r1 + ns) as u32;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }
    let belly_center = positions.len() as u32;
    positions.push([0.0, -0.05, 0.0]);
    uvs.push([0.5, 0.5]);
    let rim_start = 1 + (rings - 1) * segs;
    for s in 0..segs {
        let ns = (s + 1) % segs;
        indices.extend_from_slice(&[
            belly_center,
            (rim_start + s) as u32,
            (rim_start + ns) as u32,
        ]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Hydrofoil Flipper / Wing Segment Mesh extending outward along `+X` from joint origin `(0,0,0)`.
pub fn build_hydrofoil_flipper_mesh() -> Mesh {
    let spans = 7;
    let segs = 8;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for sp in 0..=spans {
        let t = sp as f32 / spans as f32;
        let x = t * 0.68;
        let sweep_z = t * t * 0.22;
        let chord = 0.16 * (1.0 - t * 0.72) + 0.02;
        let thick = 0.038 * (1.0 - t * 0.80) + 0.005;
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            positions.push([x, thick * a.sin(), sweep_z + chord * a.cos()]);
            uvs.push([t, s as f32 / segs as f32]);
        }
    }
    let row = segs + 1;
    for sp in 0..spans {
        for s in 0..segs {
            let i0 = (sp * row + s) as u32;
            let i1 = i0 + 1;
            let i2 = ((sp + 1) * row + s) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Muscular Vertebral Body Segment + Dorsal Fin Crest for the 28-segment Loch Ness / Abyssal Leviathan.
pub fn build_leviathan_segment_mesh() -> Mesh {
    let rings = 6;
    let segs = 14;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for r in 0..=rings {
        let t = r as f32 / rings as f32;
        let z = -0.68 + t * 1.36;
        let bulge = 1.0 - ((t - 0.5) * 1.15).powi(2) * 0.18;
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            let dorsal_ridge = if a.sin() > 0.80 {
                (a.sin() - 0.80) * 1.65
            } else {
                0.0
            };
            let rx = 0.88 * bulge;
            let ry = (0.96 + dorsal_ridge) * bulge;
            positions.push([rx * a.cos(), ry * a.sin(), z]);
            uvs.push([t, s as f32 / segs as f32]);
        }
    }
    let row = segs + 1;
    for r in 0..rings {
        for s in 0..segs {
            let i0 = (r * row + s) as u32;
            let i1 = i0 + 1;
            let i2 = ((r + 1) * row + s) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

/// Sculpted Plesiosaur / Abyssal Leviathan Cranium & Snout Mesh (`-Z` forward).
pub fn build_leviathan_head_mesh() -> Mesh {
    let rings = 9;
    let segs = 14;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for r in 0..=rings {
        let t = r as f32 / rings as f32;
        let z = -1.85 + t * 2.50;
        let profile = (t.powf(0.55)) * (1.12 - (t - 0.65).max(0.0) * 0.45);
        let brow = if (0.52..0.82).contains(&t) { 0.18 } else { 0.0 };
        let rx = 0.72 * profile + 0.06;
        let ry = (0.56 * profile + brow) + 0.05;
        for s in 0..=segs {
            let a = (s as f32 / segs as f32) * std::f32::consts::TAU;
            positions.push([rx * a.cos(), ry * a.sin(), z]);
            uvs.push([t, s as f32 / segs as f32]);
        }
    }
    let row = segs + 1;
    for r in 0..rings {
        for s in 0..segs {
            let i0 = (r * row + s) as u32;
            let i1 = i0 + 1;
            let i2 = ((r + 1) * row + s) as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i1, i2, i1, i3, i2]);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_smooth_normals();
    mesh
}

#[derive(Resource, Default)]
pub struct ExternalPropsLoaded(pub bool);

#[derive(Component)]
pub struct ExternalGlbEntity;

#[derive(Component)]
pub struct FloatingExternalBuoy {
    pub anchor_xz: Vec2,
}

pub(crate) fn spawn_default_external_props(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut state: ResMut<ExternalPropsLoaded>,
    ship_q: Query<Entity, With<crate::ship::ShipState>>,
) {
    if state.0 {
        return;
    }
    spawn_cc0_prop_entities(&mut commands, &asset_server, ship_q.iter().next());
    state.0 = true;
}

fn spawn_cc0_prop_entities(
    commands: &mut Commands,
    asset_server: &AssetServer,
    ship_entity: Option<Entity>,
) {
    // 1. Coastal & Pier Photogrammetric CC0 Props
    let world_placements: [(&str, Vec3, f32, bool); 6] = [
        (
            "models_external/ocean_buoy_1k.glb#Scene0",
            Vec3::new(56.0, 0.0, 48.0),
            1.1,
            true,
        ),
        (
            "models_external/wooden_lantern_01_1k.glb#Scene0",
            Vec3::new(PIER_END.x + 1.2, PIER_DECK_HEIGHT + 0.02, PIER_END.y + 0.8),
            1.45,
            false,
        ),
        (
            "models_external/wooden_crate_01_1k.glb#Scene0",
            Vec3::new(92.0, PIER_DECK_HEIGHT + 0.02, 80.5),
            1.2,
            false,
        ),
        (
            "models_external/barrel_03_1k.glb#Scene0",
            Vec3::new(94.2, PIER_DECK_HEIGHT + 0.02, 82.0),
            1.2,
            false,
        ),
        (
            "models_external/namaqualand_boulder_02_1k.glb#Scene0",
            Vec3::new(
                ISLAND_CENTER.x - 18.0,
                seabed_height(ISLAND_CENTER.x - 18.0, ISLAND_CENTER.y - 12.0) - 0.15,
                ISLAND_CENTER.y - 12.0,
            ),
            1.8,
            false,
        ),
        (
            "models_external/namaqualand_boulder_02_1k.glb#Scene0",
            Vec3::new(
                ISLAND_CENTER.x - 26.0,
                seabed_height(ISLAND_CENTER.x - 26.0, ISLAND_CENTER.y + 6.0) - 0.15,
                ISLAND_CENTER.y + 6.0,
            ),
            2.1,
            false,
        ),
    ];

    for (idx, (path, pos, sc, is_buoy)) in world_placements.into_iter().enumerate() {
        let mut ecmd = commands.spawn((
            Name::new(format!("ExternalCC0Prop_{idx}")),
            WorldAssetRoot(asset_server.load(path)),
            Transform::from_translation(pos).with_scale(Vec3::splat(sc)),
            ExternalGlbEntity,
        ));
        if is_buoy {
            ecmd.insert(FloatingExternalBuoy {
                anchor_xz: Vec2::new(pos.x, pos.z),
            });
        }
    }

    // 2. Deck Cargo & Hanging Lantern aboard Nautilus IV!
    if let Some(ship_e) = ship_entity {
        let deck_y = crate::ship::SHIP_DECK_Y;
        commands.entity(ship_e).with_children(|ship| {
            ship.spawn((
                WorldAssetRoot(asset_server.load("models_external/wooden_crate_01_1k.glb#Scene0")),
                Transform::from_xyz(-1.35, deck_y + 0.02, 2.35).with_scale(Vec3::splat(0.92)),
                NotShadowCaster,
                ExternalGlbEntity,
            ));
            ship.spawn((
                WorldAssetRoot(asset_server.load("models_external/barrel_03_1k.glb#Scene0")),
                Transform::from_xyz(1.42, deck_y + 0.02, 2.55).with_scale(Vec3::splat(0.95)),
                NotShadowCaster,
                ExternalGlbEntity,
            ));
            ship.spawn((
                WorldAssetRoot(asset_server.load("models_external/wooden_lantern_01_1k.glb#Scene0")),
                Transform::from_xyz(0.88, deck_y + 1.04, -2.55).with_scale(Vec3::splat(0.85)),
                NotShadowCaster,
                ExternalGlbEntity,
            ));
        });
    }
}

/// Toggles real CC0 Poly Haven `.glb` assets when pressing `F8` (enabled by default on boot!).
fn toggle_external_island_props(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    asset_server: Res<AssetServer>,
    mut state: ResMut<ExternalPropsLoaded>,
    existing: Query<Entity, With<ExternalGlbEntity>>,
    ship_q: Query<Entity, With<crate::ship::ShipState>>,
) {
    if !keys.just_pressed(KeyCode::F8) {
        return;
    }
    if state.0 {
        for e in &existing {
            commands.entity(e).despawn();
        }
        state.0 = false;
    } else {
        spawn_cc0_prop_entities(&mut commands, &asset_server, ship_q.iter().next());
        state.0 = true;
    }
}

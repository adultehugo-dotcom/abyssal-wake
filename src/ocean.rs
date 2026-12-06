use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::{
    ship::ShipState,
    wave_field::{ISLAND_CENTER, OceanWeather, WeatherRegime},
};

pub type OceanMaterial = ExtendedMaterial<StandardMaterial, OceanExtension>;

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct OceanExtension {
    #[uniform(100)]
    pub params: OceanShaderUniform,
}

impl MaterialExtension for OceanExtension {
    fn vertex_shader() -> ShaderRef {
        "shaders/ocean.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/ocean.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default)]
pub struct OceanShaderUniform {
    pub time_weather: Vec4,
    pub wind_sun: Vec4,
    pub ship_wake: Vec4,
    pub disturbance: Vec4,
    pub island_info: Vec4,
    pub wave0: Vec4,
    pub wave1: Vec4,
    pub wave2: Vec4,
    pub wave3: Vec4,
    pub wave4: Vec4,
    pub wave5: Vec4,
}

#[derive(Component)]
pub struct OceanSurfaceFollow;

#[derive(Component)]
pub struct SunMoonLight;

pub struct OceanWeatherPlugin;

impl Plugin for OceanWeatherPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(OceanWeather::default())
            .insert_resource(DirectionalLightShadowMap {
                size: if cfg!(target_arch = "wasm32") { 1024 } else { 2048 },
            })
            .insert_resource(ClearColor(Color::srgb(0.05, 0.08, 0.12)))
            .add_plugins(MaterialPlugin::<OceanMaterial>::default())
            .add_systems(Update, sync_ocean_shader_and_clipmap)
            .add_systems(
                Update,
                (
                    update_weather_and_lightning,
                    render_storm_rain_and_lightning,
                )
                    .run_if(crate::loading::is_game_ready),
            );
    }
}

pub(crate) fn setup_ocean_and_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut ocean_materials: ResMut<Assets<OceanMaterial>>,
    weather: Res<OceanWeather>,
) {
    let ocean_mesh = meshes.add(build_concentric_ocean_mesh());
    let ocean_mat = ocean_materials.add(ExtendedMaterial {
        base: StandardMaterial {
            base_color: Color::srgb(0.01, 0.04, 0.07),
            perceptual_roughness: 0.08,
            metallic: 0.02,
            reflectance: 0.6,
            ..default()
        },
        extension: OceanExtension {
            params: build_uniform_from_weather(&weather, Vec3::ZERO, 0.0, 0.0),
        },
    });

    commands.spawn((
        Name::new("OceanClipmap"),
        Mesh3d(ocean_mesh),
        MeshMaterial3d(ocean_mat),
        Transform::IDENTITY,
        // Disable CPU frustum culling because GPU vertex shader displaces waves up to +/- 8m
        bevy::camera::visibility::NoFrustumCulling,
        OceanSurfaceFollow,
    ));

    // Sun / Storm Moon Directional Light with Cascaded Shadow Maps
    let cascade_shadow_config = CascadeShadowConfigBuilder {
        num_cascades: 3,
        first_cascade_far_bound: 22.0,
        maximum_distance: 220.0,
        ..default()
    }
    .build();

    commands.spawn((
        Name::new("MaritimeSunLight"),
        DirectionalLight {
            color: Color::srgb(0.88, 0.84, 0.78),
            illuminance: 9_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        cascade_shadow_config,
        Transform::from_xyz(-80.0, 26.0, -70.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunMoonLight,
    ));

    // Ambient skylight so dark troughs still reveal silhouette geometry
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.24, 0.33, 0.44),
        brightness: 210.0,
        ..default()
    });
}

fn build_uniform_from_weather(
    weather: &OceanWeather,
    ship_pos: Vec3,
    ship_speed: f32,
    ship_heading: f32,
) -> OceanShaderUniform {
    let pack_wave = |i: usize| -> Vec4 {
        let w = weather.waves[i];
        Vec4::new(w.dir.x, w.dir.y, w.amplitude, w.wavelength)
    };
    let wind_ms = weather.wind_velocity_ms().length();
    OceanShaderUniform {
        time_weather: Vec4::new(
            weather.time,
            weather.wave_scale,
            weather.choppiness,
            weather.lightning_flash,
        ),
        wind_sun: Vec4::new(
            weather.wind_dir.x,
            weather.wind_dir.y,
            wind_ms,
            weather.sun_elevation,
        ),
        ship_wake: Vec4::new(ship_pos.x, ship_pos.z, ship_speed, ship_heading),
        disturbance: Vec4::new(
            weather.disturbance_pos.x,
            weather.disturbance_pos.y,
            weather.disturbance_strength,
            weather.cloud_darkness,
        ),
        island_info: Vec4::new(
            ISLAND_CENTER.x,
            ISLAND_CENTER.y,
            weather.fog_density,
            weather.rain_intensity,
        ),
        wave0: pack_wave(0),
        wave1: pack_wave(1),
        wave2: pack_wave(2),
        wave3: pack_wave(3),
        wave4: pack_wave(4),
        wave5: pack_wave(5),
    }
}

/// Builds a multi-resolution polar/concentric ocean mesh:
/// Ultra-dense vertices near `(0, 0)` (0.6m spacing around boat & player) smoothly expanding
/// out to an 850m horizon radius in a single draw call (~38k triangles -> 60-144 FPS).
fn build_concentric_ocean_mesh() -> Mesh {
    let radial_rings: usize = 118;
    let angular_segments: usize = 164;
    let max_radius: f32 = 860.0;

    let mut positions = Vec::with_capacity((radial_rings + 1) * (angular_segments + 1) + 1);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(radial_rings * angular_segments * 6);

    // Center vertex
    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.0, 0.0]);
    colors.push([0.0, 0.0, 1.0, 1.0]);

    for r_idx in 1..=radial_rings {
        let t = r_idx as f32 / radial_rings as f32;
        // Cubic radial distribution concentrates ~65% of triangles within 0..55m of the camera/boat!
        let radius = max_radius * (0.045 * t + 0.955 * t * t * t);
        for a_idx in 0..angular_segments {
            let theta = (a_idx as f32 / angular_segments as f32) * std::f32::consts::TAU;
            let (s, c) = theta.sin_cos();
            let x = radius * c;
            let z = radius * s;
            positions.push([x, 0.0, z]);
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([x * 0.05, z * 0.05]);
            colors.push([0.0, 0.0, 1.0, 1.0]);
        }
    }

    // Inner fan connecting center vertex (0) to ring 1
    for a_idx in 0..angular_segments {
        let next_a = (a_idx + 1) % angular_segments;
        indices.push(0);
        indices.push(1 + next_a as u32);
        indices.push(1 + a_idx as u32);
    }

    // Concentric quads
    for r_idx in 1..radial_rings {
        let ring_start = 1 + (r_idx - 1) * angular_segments;
        let next_ring_start = 1 + r_idx * angular_segments;
        for a_idx in 0..angular_segments {
            let next_a = (a_idx + 1) % angular_segments;
            let i0 = (ring_start + a_idx) as u32;
            let i1 = (ring_start + next_a) as u32;
            let i2 = (next_ring_start + a_idx) as u32;
            let i3 = (next_ring_start + next_a) as u32;

            indices.push(i0);
            indices.push(i1);
            indices.push(i2);

            indices.push(i1);
            indices.push(i3);
            indices.push(i2);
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

fn update_weather_and_lightning(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut weather: ResMut<OceanWeather>,
    ship_q: Query<&Transform, With<ShipState>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), (With<SunMoonLight>, Without<ShipState>)>,
    mut fog_q: Query<&mut DistanceFog>,
) {
    let dt = time.delta_secs().min(0.05);
    weather.time += dt;

    // Manual weather regime hotkeys (F1..F4, F5 toggles automatic storm evolution)
    if keys.just_pressed(KeyCode::F1) {
        weather.regime = WeatherRegime::CalmFog;
        weather.auto_cycle = false;
    } else if keys.just_pressed(KeyCode::F2) {
        weather.regime = WeatherRegime::FreshSwell;
        weather.auto_cycle = false;
    } else if keys.just_pressed(KeyCode::F3) {
        weather.regime = WeatherRegime::ViolentStorm;
        weather.auto_cycle = false;
    } else if keys.just_pressed(KeyCode::F4) {
        weather.regime = WeatherRegime::AbyssalSquall;
        weather.auto_cycle = false;
    } else if keys.just_pressed(KeyCode::F5) {
        weather.auto_cycle = !weather.auto_cycle;
    }

    // Dynamic regional & temporal weather progression: sailing deep into the Abyssal Trench
    // naturally draws squalls and heavy storm clouds!
    if weather.auto_cycle {
        weather.regime_timer += dt;
        let ship_xz = ship_q
            .iter()
            .next()
            .map(|t| Vec2::new(t.translation.x, t.translation.z))
            .unwrap_or(Vec2::ZERO);
        let abyss_dist = ship_xz.distance(crate::wave_field::ABYSS_TRENCH_CENTER);

        if abyss_dist < 135.0 {
            weather.regime = WeatherRegime::AbyssalSquall;
        } else if weather.regime_timer > 52.0 {
            weather.regime_timer = 0.0;
            weather.regime = match weather.regime {
                WeatherRegime::CalmFog => WeatherRegime::FreshSwell,
                WeatherRegime::FreshSwell => WeatherRegime::ViolentStorm,
                WeatherRegime::ViolentStorm => WeatherRegime::CalmFog,
                WeatherRegime::AbyssalSquall => WeatherRegime::ViolentStorm,
            };
        }
    }

    let (t_wind, t_wave, t_chop, t_fog, t_rain, t_dark) = weather.regime_targets();
    let blend = (dt * 0.42).clamp(0.0, 1.0);
    weather.wind_speed_knots = weather.wind_speed_knots.lerp(t_wind, blend);
    weather.wave_scale = weather.wave_scale.lerp(t_wave, blend);
    weather.choppiness = weather.choppiness.lerp(t_chop, blend);
    weather.fog_density = weather.fog_density.lerp(t_fog, blend);
    weather.rain_intensity = weather.rain_intensity.lerp(t_rain, blend);
    weather.cloud_darkness = weather.cloud_darkness.lerp(t_dark, blend);

    // Natural turbulent gusts & slowly shifting wind azimuth
    let t = weather.time;
    weather.gust_factor = 1.0 + 0.22 * (t * 0.43).sin() + 0.13 * (t * 1.17).cos();
    let wind_angle = 0.62 + 0.28 * (t * 0.035).sin();
    weather.wind_dir = Vec2::new(wind_angle.cos(), wind_angle.sin()).normalize();

    // Decay local Leviathan water disturbance smoothly
    weather.disturbance_strength = (weather.disturbance_strength - dt * 1.35).max(0.0);

    // Lightning flashes during storms
    weather.lightning_flash = (weather.lightning_flash - dt * 5.8).max(0.0);
    if weather.rain_intensity > 0.55 {
        weather.lightning_cooldown -= dt;
        if weather.lightning_cooldown <= 0.0 {
            weather.lightning_flash = 1.0;
            let next = 6.5 + ((t * 37.13).sin().abs()) * 11.0;
            weather.lightning_cooldown = next;
            let az = (t * 19.7).sin() * std::f32::consts::PI;
            weather.lightning_dir = Vec3::new(az.cos() * 0.75, 0.65, az.sin() * 0.75).normalize();
            // Speed-of-sound thunder delay (0.8s to 3.2s)
            weather.pending_thunder_delay = Some(0.75 + ((t * 11.3).cos().abs()) * 2.1);
        }
    }

    // Atmosphere, sky clear color, directional sun/lightning, and exponential sea fog
    let dark = weather.cloud_darkness;
    let flash = weather.lightning_flash;
    let sky_r = (0.22 * (1.0 - dark * 0.68) + flash * 0.48).clamp(0.035, 1.0);
    let sky_g = (0.29 * (1.0 - dark * 0.65) + flash * 0.54).clamp(0.050, 1.0);
    let sky_b = (0.37 * (1.0 - dark * 0.60) + flash * 0.68).clamp(0.075, 1.0);
    clear_color.0 = Color::srgb(sky_r, sky_g, sky_b);

    ambient.brightness = 460.0 * (1.0 - dark * 0.42) + flash * 1_850.0;
    ambient.color = Color::srgb(
        0.30 + flash * 0.45,
        0.40 + flash * 0.45,
        0.54 + flash * 0.45,
    );

    for (mut sun, mut sun_tf) in &mut sun_q {
        if flash > 0.22 {
            sun.illuminance = 30_000.0 * flash;
            sun.color = Color::srgb(0.82, 0.90, 1.0);
            *sun_tf = Transform::from_translation(weather.lightning_dir * 120.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        } else {
            sun.illuminance = 12_500.0 * (1.0 - dark * 0.58).max(0.32);
            sun.color = Color::srgb(
                0.92 - dark * 0.22,
                0.86 - dark * 0.14,
                0.82 - dark * 0.04,
            );
            let sun_pos = Vec3::new(-95.0, 32.0 * (1.0 - dark * 0.30), -78.0);
            *sun_tf = Transform::from_translation(sun_pos).looking_at(Vec3::ZERO, Vec3::Y);
        }
    }

    for mut fog in &mut fog_q {
        fog.color = Color::srgba(sky_r * 0.88, sky_g * 0.90, sky_b * 0.94, 1.0);
        fog.directional_light_color = if flash > 0.2 {
            Color::srgba(0.85, 0.92, 1.0, 0.65)
        } else {
            Color::srgba(0.65, 0.60, 0.52, 0.28 * (1.0 - dark))
        };
        fog.falloff = FogFalloff::ExponentialSquared {
            density: weather.fog_density,
        };
    }
}

fn sync_ocean_shader_and_clipmap(
    weather: Res<OceanWeather>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    ship_q: Query<(&Transform, &ShipState), Without<OceanSurfaceFollow>>,
    mut ocean_q: Query<(&mut Transform, &MeshMaterial3d<OceanMaterial>), With<OceanSurfaceFollow>>,
    mut ocean_mats: ResMut<Assets<OceanMaterial>>,
) {
    let cam_pos = cam_q
        .iter()
        .next()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let (ship_pos, ship_speed, ship_heading) = ship_q
        .iter()
        .next()
        .map(|(tf, st)| {
            let fwd = tf.forward().as_vec3();
            let heading = fwd.x.atan2(fwd.z);
            (tf.translation, st.linear_velocity.length(), heading)
        })
        .unwrap_or((Vec3::ZERO, 0.0, 0.0));

    let uniform = build_uniform_from_weather(&weather, ship_pos, ship_speed, ship_heading);

    for (mut ocean_tf, mat_handle) in &mut ocean_q {
        // Snap horizontal translation to 2m grid so near-field triangles stay centered on the camera
        ocean_tf.translation.x = (cam_pos.x * 0.5).round() * 2.0;
        ocean_tf.translation.z = (cam_pos.z * 0.5).round() * 2.0;
        if let Some(mut mat) = ocean_mats.get_mut(&mat_handle.0) {
            mat.extension.params = uniform;
        }
    }
}

/// Renders slanting storm rain streaks driven by real wind velocity + jagged lightning bolts in the sky!
fn render_storm_rain_and_lightning(
    weather: Res<OceanWeather>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    mut gizmos: Gizmos,
) {
    let Some(cam_gt) = cam_q.iter().next() else {
        return;
    };
    let cam_pos = cam_gt.translation();

    if weather.rain_intensity > 0.08 {
        let count = (weather.rain_intensity * 210.0) as usize;
        let wind_v = weather.wind_velocity_ms();
        let drop_vel = Vec3::new(wind_v.x * 0.65, -24.0, wind_v.z * 0.65);
        let streak = drop_vel * 0.042;
        let alpha = (weather.rain_intensity * 0.34).clamp(0.05, 0.38);
        let rain_col = Color::srgba(0.72, 0.80, 0.90, alpha);

        for i in 0..count {
            let fi = i as f32;
            let hx = ((fi * 12.9898).sin() * 43758.547).fract().abs() - 0.5;
            let hz = ((fi * 78.2330).sin() * 29431.193).fract().abs() - 0.5;
            let hy = ((fi * 39.4251).sin() * 19283.711).fract().abs();

            let cycle = (hy + weather.time * (1.55 + (i % 5) as f32 * 0.14)).fract();
            let y = cam_pos.y + 16.0 - cycle * 28.0;
            let drift = (1.0 - cycle) * 0.35;
            let p = Vec3::new(
                cam_pos.x + hx * 46.0 - wind_v.x * drift,
                y,
                cam_pos.z + hz * 46.0 - wind_v.z * drift,
            );
            gizmos.line(p, p + streak, rain_col);
        }
    }

    // Visible forked lightning bolt in the storm clouds during active flash
    if weather.lightning_flash > 0.35 {
        let base_sky = cam_pos
            + Vec3::new(
                weather.lightning_dir.x * 260.0,
                145.0,
                weather.lightning_dir.z * 260.0,
            );
        let bolt_col = Color::srgba(0.88, 0.94, 1.0, weather.lightning_flash);
        let mut cur = base_sky;
        for seg in 0..10 {
            let fs = seg as f32 + weather.time * 3.0;
            let jx = ((fs * 17.3).sin()) * 9.5;
            let jz = ((fs * 31.7).cos()) * 9.5;
            let next = cur + Vec3::new(jx, -14.5, jz);
            gizmos.line(cur, next, bolt_col);
            if seg == 4 || seg == 6 {
                let branch = next + Vec3::new(-jx * 1.9, -18.0, jz * 1.6);
                gizmos.line(next, branch, bolt_col.with_alpha(weather.lightning_flash * 0.65));
            }
            cur = next;
        }
    }
}

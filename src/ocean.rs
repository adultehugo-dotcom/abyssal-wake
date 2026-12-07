use bevy::{
    asset::RenderAssetUsages,
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, NotShadowCaster},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::{
    ship::{ExploitationLedger, ShipState},
    wave_field::{ISLAND_CENTER, OceanWeather, WeatherRegime},
};

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct OceanMaterial {
    #[uniform(0)]
    pub params: OceanShaderUniform,
}

impl Material for OceanMaterial {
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
    pub sun_dir_warmth: Vec4,
    pub ship_wake: Vec4,
    pub ship_beam_bio: Vec4,
    pub disturbance: Vec4,
    pub island_info: Vec4,
    pub wave0: Vec4,
    pub wave1: Vec4,
    pub wave2: Vec4,
    pub wave3: Vec4,
    pub wave4: Vec4,
    pub wave5: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyDomeMaterial {
    #[uniform(0)]
    pub params: SkyShaderUniform,
}

impl Material for SkyDomeMaterial {
    fn vertex_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(ShaderType, Reflect, Debug, Clone, Copy, Default)]
pub struct SkyShaderUniform {
    pub time_cycle: Vec4,
    pub sun_lightning: Vec4,
    pub wind_atmo: Vec4,
}

#[derive(Component)]
pub struct OceanSurfaceFollow;

#[derive(Component)]
pub struct SkyDomeFollow;

#[derive(Component)]
pub struct SunMoonLight;

pub struct OceanWeatherPlugin;

impl Plugin for OceanWeatherPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(OceanWeather::default())
            .insert_resource(DirectionalLightShadowMap {
                size: if cfg!(target_arch = "wasm32") { 1024 } else { 2048 },
            })
            .insert_resource(ClearColor(Color::srgb(0.11, 0.17, 0.24)))
            .add_plugins((
                MaterialPlugin::<OceanMaterial>::default(),
                MaterialPlugin::<SkyDomeMaterial>::default(),
            ))
            .add_systems(Update, sync_ocean_and_sky_shaders)
            .add_systems(
                Update,
                (
                    update_weather_day_cycle_and_lightning,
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
    mut sky_materials: ResMut<Assets<SkyDomeMaterial>>,
    weather: Res<OceanWeather>,
) {
    let ocean_mesh = meshes.add(build_concentric_ocean_mesh());
    let ocean_mat = ocean_materials.add(OceanMaterial {
        params: build_ocean_uniform(
            &weather,
            Vec3::ZERO,
            0.0,
            0.0,
            Vec2::new(0.0, -1.0),
            1.0,
            0.0,
        ),
    });

    commands.spawn((
        Name::new("OceanClipmap"),
        Mesh3d(ocean_mesh),
        MeshMaterial3d(ocean_mat),
        Transform::IDENTITY,
        bevy::camera::visibility::NoFrustumCulling,
        NotShadowCaster,
        OceanSurfaceFollow,
    ));

    // Inverted Atmospheric Sky Dome surrounding the entire 860m sea clipmap
    let sky_mesh = meshes.add(build_inverted_sky_dome_mesh(900.0));
    let sky_mat = sky_materials.add(SkyDomeMaterial {
        params: build_sky_uniform(&weather),
    });

    commands.spawn((
        Name::new("MaritimeSkyDome"),
        Mesh3d(sky_mesh),
        MeshMaterial3d(sky_mat),
        Transform::IDENTITY,
        bevy::camera::visibility::NoFrustumCulling,
        NotShadowCaster,
        SkyDomeFollow,
    ));

    // Sun / Storm Moon Directional Light with Cascaded Shadow Maps
    let cascade_shadow_config = CascadeShadowConfigBuilder {
        num_cascades: 3,
        first_cascade_far_bound: 24.0,
        maximum_distance: 230.0,
        ..default()
    }
    .build();

    commands.spawn((
        Name::new("MaritimeSunLight"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.78, 0.56),
            illuminance: 24_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        cascade_shadow_config,
        Transform::from_translation(weather.sun_dir * 120.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunMoonLight,
    ));

    // Luminous twilight maritime skylight so rusted hull, deck & cliffs are crisp and readable
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.42, 0.52, 0.64),
        brightness: 1_350.0,
        ..default()
    });
}

fn build_sky_uniform(weather: &OceanWeather) -> SkyShaderUniform {
    let eff_fog = weather.fog_density + weather.creeping_fog_boost;
    SkyShaderUniform {
        time_cycle: Vec4::new(
            weather.time,
            weather.daylight_factor,
            weather.twilight_warmth,
            weather.cloud_darkness,
        ),
        sun_lightning: Vec4::new(
            weather.sun_dir.x,
            weather.sun_dir.y,
            weather.sun_dir.z,
            weather.lightning_flash,
        ),
        wind_atmo: Vec4::new(
            weather.wind_dir.x,
            weather.wind_dir.y,
            eff_fog,
            weather.anomaly_interference,
        ),
    }
}

fn build_ocean_uniform(
    weather: &OceanWeather,
    ship_pos: Vec3,
    ship_speed: f32,
    ship_heading: f32,
    searchlight_dir_xz: Vec2,
    searchlight_power: f32,
    lighthouse_angle: f32,
) -> OceanShaderUniform {
    let pack_wave = |i: usize| -> Vec4 {
        let w = weather.waves[i];
        Vec4::new(w.dir.x, w.dir.y, w.amplitude, w.wavelength)
    };
    let wind_ms = weather.wind_velocity_ms().length();
    let eff_fog = weather.fog_density + weather.creeping_fog_boost;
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
            weather.daylight_factor,
        ),
        sun_dir_warmth: Vec4::new(
            weather.sun_dir.x,
            weather.sun_dir.y,
            weather.sun_dir.z,
            weather.twilight_warmth,
        ),
        ship_wake: Vec4::new(ship_pos.x, ship_pos.z, ship_speed, ship_heading),
        ship_beam_bio: Vec4::new(
            searchlight_dir_xz.x,
            searchlight_dir_xz.y,
            searchlight_power,
            weather.bioluminescence,
        ),
        disturbance: Vec4::new(
            weather.disturbance_pos.x,
            weather.disturbance_pos.y,
            weather.disturbance_strength,
            weather.cloud_darkness,
        ),
        island_info: Vec4::new(
            ISLAND_CENTER.x,
            ISLAND_CENTER.y,
            eff_fog,
            lighthouse_angle,
        ),
        wave0: pack_wave(0),
        wave1: pack_wave(1),
        wave2: pack_wave(2),
        wave3: pack_wave(3),
        wave4: pack_wave(4),
        wave5: pack_wave(5),
    }
}

/// Builds an inward-facing hemisphere/sphere dome (`radius = 900m`) for the procedural sky shader.
fn build_inverted_sky_dome_mesh(radius: f32) -> Mesh {
    let lat_rings: usize = 28;
    let lon_segs: usize = 48;

    let mut positions = Vec::with_capacity((lat_rings + 1) * (lon_segs + 1));
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(lat_rings * lon_segs * 6);

    for lat in 0..=lat_rings {
        let v = lat as f32 / lat_rings as f32;
        // Cover from -0.22 rad below horizon up to +PI/2 zenith
        let phi = -0.24 + v * (std::f32::consts::FRAC_PI_2 + 0.24);
        let (sin_phi, cos_phi) = phi.sin_cos();
        for lon in 0..=lon_segs {
            let u = lon as f32 / lon_segs as f32;
            let theta = u * std::f32::consts::TAU;
            let (sin_th, cos_th) = theta.sin_cos();
            let dir = Vec3::new(cos_phi * cos_th, sin_phi, cos_phi * sin_th);
            positions.push((dir * radius).to_array());
            normals.push((-dir).to_array());
            uvs.push([u, v]);
        }
    }

    let row = lon_segs + 1;
    for lat in 0..lat_rings {
        for lon in 0..lon_segs {
            let i0 = (lat * row + lon) as u32;
            let i1 = i0 + 1;
            let i2 = ((lat + 1) * row + lon) as u32;
            let i3 = i2 + 1;
            // Inward-facing winding so the inside of the dome renders cleanly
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
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds a multi-resolution polar/concentric ocean mesh:
/// Ultra-dense vertices near `(0, 0)` (0.6m spacing around boat & player) smoothly expanding
/// out to an 860m horizon radius in a single draw call (~38k triangles).
fn build_concentric_ocean_mesh() -> Mesh {
    let radial_rings: usize = 118;
    let angular_segments: usize = 164;
    let max_radius: f32 = 860.0;

    let mut positions = Vec::with_capacity((radial_rings + 1) * (angular_segments + 1) + 1);
    let mut normals = Vec::with_capacity(positions.capacity());
    let mut uvs = Vec::with_capacity(positions.capacity());
    let mut colors = Vec::with_capacity(positions.capacity());
    let mut indices = Vec::with_capacity(radial_rings * angular_segments * 6);

    positions.push([0.0, 0.0, 0.0]);
    normals.push([0.0, 1.0, 0.0]);
    uvs.push([0.0, 0.0]);
    colors.push([0.0, 0.0, 1.0, 1.0]);

    for r_idx in 1..=radial_rings {
        let t = r_idx as f32 / radial_rings as f32;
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

    for a_idx in 0..angular_segments {
        let next_a = (a_idx + 1) % angular_segments;
        indices.push(0);
        indices.push(1 + next_a as u32);
        indices.push(1 + a_idx as u32);
    }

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

fn update_weather_day_cycle_and_lightning(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut weather: ResMut<OceanWeather>,
    mut ledger: ResMut<ExploitationLedger>,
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

    // Time-of-day controls: [P] steps through Golden Twilight -> Starry Night -> Dawn -> Pale Day; [O] pauses cycle
    if keys.just_pressed(KeyCode::KeyP) {
        weather.day_cycle_phase = (weather.day_cycle_phase + 0.25).fract();
    }
    if keys.just_pressed(KeyCode::KeyO) {
        weather.day_cycle_paused = !weather.day_cycle_paused;
        ledger.push_msg(if weather.day_cycle_paused {
            "Cycle jour-nuit verrouillé sur l'éclairage actuel"
        } else {
            "Cycle jour-nuit progressif réactivé"
        });
    }

    // Progressive day-twilight-night cycle (~240s per full maritime cycle)
    if !weather.day_cycle_paused {
        weather.day_cycle_phase = (weather.day_cycle_phase + dt / 240.0).fract();
    }

    // Evaluate solar elevation & azimuth starting at Golden Twilight (phase = 0.0 -> elev = +0.25 rad)
    let cycle_ang = weather.day_cycle_phase * std::f32::consts::TAU;
    // At phase = 0: cos = +1, sin = 0 -> smooth offset so phase 0 is warm sunset (+0.25 rad descending slowly)
    let sun_elev = 0.14 + 0.44 * (cycle_ang + 1.32).cos();
    let sun_az = -2.25 + cycle_ang * 0.85;
    weather.sun_elevation = sun_elev;
    weather.sun_dir = Vec3::new(
        sun_az.cos() * sun_elev.cos().max(0.15),
        sun_elev,
        sun_az.sin() * sun_elev.cos().max(0.15),
    )
    .normalize();

    weather.daylight_factor = ((sun_elev + 0.16) / 0.62).clamp(0.0, 1.0);
    // Twilight warmth peaks whenever the sun is near the horizon (-0.10 .. +0.34 rad)
    weather.twilight_warmth = (1.0 - ((sun_elev - 0.12).abs() / 0.30)).clamp(0.0, 1.0);

    if keys.just_pressed(KeyCode::KeyP) {
        ledger.push_msg(format!(
            "Heure maritime : {}",
            weather.time_of_day_label_fr()
        ));
    }

    // Dynamic regional & temporal weather progression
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
        } else if weather.regime_timer > 64.0 {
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

    // Turbulent wind gusts & slowly shifting wind azimuth
    let t = weather.time;
    weather.gust_factor = 1.0 + 0.22 * (t * 0.43).sin() + 0.13 * (t * 1.17).cos();
    let wind_angle = 0.62 + 0.28 * (t * 0.035).sin();
    weather.wind_dir = Vec2::new(wind_angle.cos(), wind_angle.sin()).normalize();

    weather.disturbance_strength = (weather.disturbance_strength - dt * 1.35).max(0.0);

    // Lightning flashes during storms or intense abyssal anomalies
    weather.lightning_flash = (weather.lightning_flash - dt * 5.8).max(0.0);
    if weather.rain_intensity > 0.55 || weather.anomaly_interference > 0.78 {
        weather.lightning_cooldown -= dt;
        if weather.lightning_cooldown <= 0.0 {
            weather.lightning_flash = 1.0;
            let next = 6.0 + ((t * 37.13).sin().abs()) * 10.0;
            weather.lightning_cooldown = next;
            let az = (t * 19.7).sin() * std::f32::consts::PI;
            weather.lightning_dir = Vec3::new(az.cos() * 0.75, 0.65, az.sin() * 0.75).normalize();
            weather.pending_thunder_delay = Some(0.75 + ((t * 11.3).cos().abs()) * 2.1);
        }
    }

    let dark = weather.cloud_darkness;
    let flash = weather.lightning_flash;
    let day = weather.daylight_factor;
    let warmth = weather.twilight_warmth;

    // Horizon fog & ClearColor matched to SkyDome horizon so distant silhouettes blend naturally
    let hor_r = (0.04 + day * 0.32 + warmth * 0.22) * (1.0 - dark * 0.48) + flash * 0.42;
    let hor_g = (0.07 + day * 0.36 + warmth * 0.11) * (1.0 - dark * 0.46) + flash * 0.50;
    let hor_b = (0.11 + day * 0.42 + warmth * 0.04) * (1.0 - dark * 0.42) + flash * 0.65;
    clear_color.0 = Color::srgb(
        hor_r.clamp(0.025, 1.0),
        hor_g.clamp(0.040, 1.0),
        hor_b.clamp(0.065, 1.0),
    );

    // Generous PBR Ambient Light so old rusted ship metal & rocky cliffs never turn pitch-black!
    ambient.brightness =
        (680.0 + day * 1_180.0) * (1.0 - dark * 0.32) + flash * 2_400.0;
    ambient.color = Color::srgb(
        (0.34 + warmth * 0.20 + flash * 0.38).min(1.0),
        (0.44 + warmth * 0.08 + flash * 0.38).min(1.0),
        (0.58 - warmth * 0.06 + flash * 0.40).clamp(0.30, 1.0),
    );

    for (mut sun, mut sun_tf) in &mut sun_q {
        if flash > 0.22 {
            sun.illuminance = 38_000.0 * flash;
            sun.color = Color::srgb(0.84, 0.92, 1.0);
            *sun_tf = Transform::from_translation(weather.lightning_dir * 130.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        } else if weather.sun_dir.y > 0.02 {
            // Luminous Golden Twilight or Northern Day Sun
            sun.illuminance = (14_000.0 + day * 21_000.0) * (1.0 - dark * 0.46).max(0.40);
            sun.color = Color::srgb(
                1.0,
                (0.94 - warmth * 0.22 - dark * 0.08).clamp(0.62, 1.0),
                (0.88 - warmth * 0.40 - dark * 0.06).clamp(0.42, 1.0),
            );
            let light_dir = Vec3::new(
                weather.sun_dir.x,
                weather.sun_dir.y.max(0.14),
                weather.sun_dir.z,
            )
            .normalize();
            *sun_tf = Transform::from_translation(light_dir * 130.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        } else {
            // Crisp Silvery-Blue Moonlight at Night so silhouettes, foam & deck remain clearly readable!
            let moon_dir = Vec3::new(
                -weather.sun_dir.x,
                (-weather.sun_dir.y + 0.32).max(0.28),
                -weather.sun_dir.z,
            )
            .normalize();
            sun.illuminance = 7_200.0 * (1.0 - dark * 0.40).max(0.45);
            sun.color = Color::srgb(0.66, 0.80, 0.98);
            *sun_tf = Transform::from_translation(moon_dir * 130.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        }
    }

    let eff_fog = weather.fog_density + weather.creeping_fog_boost;
    for mut fog in &mut fog_q {
        fog.color = Color::srgba(
            hor_r.clamp(0.025, 0.95),
            hor_g.clamp(0.040, 0.95),
            hor_b.clamp(0.065, 0.98),
            1.0,
        );
        fog.directional_light_color = if flash > 0.2 {
            Color::srgba(0.85, 0.92, 1.0, 0.65)
        } else {
            Color::srgba(1.0, 0.72, 0.42, (0.38 * warmth + 0.14 * day) * (1.0 - dark * 0.6))
        };
        fog.falloff = FogFalloff::ExponentialSquared { density: eff_fog };
    }
}

fn sync_ocean_and_sky_shaders(
    time: Res<Time>,
    weather: Res<OceanWeather>,
    cam_q: Query<&GlobalTransform, With<Camera3d>>,
    ship_q: Query<(&Transform, &ShipState), (Without<OceanSurfaceFollow>, Without<SkyDomeFollow>)>,
    mut ocean_q: Query<
        (&mut Transform, &MeshMaterial3d<OceanMaterial>),
        (With<OceanSurfaceFollow>, Without<SkyDomeFollow>),
    >,
    mut sky_q: Query<
        (&mut Transform, &MeshMaterial3d<SkyDomeMaterial>),
        (With<SkyDomeFollow>, Without<OceanSurfaceFollow>),
    >,
    mut ocean_mats: ResMut<Assets<OceanMaterial>>,
    mut sky_mats: ResMut<Assets<SkyDomeMaterial>>,
) {
    let cam_pos = cam_q
        .iter()
        .next()
        .map(|gt| gt.translation())
        .unwrap_or(Vec3::ZERO);

    let (ship_pos, ship_speed, ship_heading, beam_dir_xz, beam_power) = ship_q
        .iter()
        .next()
        .map(|(tf, st)| {
            let fwd = tf.forward().as_vec3();
            let heading = fwd.x.atan2(fwd.z);
            let beam_rot = tf.rotation * Quat::from_rotation_y(st.searchlight_yaw);
            let b_fwd = beam_rot * Vec3::NEG_Z;
            let b_xz = Vec2::new(b_fwd.x, b_fwd.z).normalize_or_zero();
            let pwr = if st.searchlight_on {
                weather.power_blackout_factor
            } else {
                0.0
            };
            (tf.translation, st.linear_velocity.length(), heading, b_xz, pwr)
        })
        .unwrap_or((Vec3::ZERO, 0.0, 0.0, Vec2::new(0.0, -1.0), 1.0));

    let lighthouse_angle = time.elapsed_secs() * 0.65;
    let ocean_uniform = build_ocean_uniform(
        &weather,
        ship_pos,
        ship_speed,
        ship_heading,
        beam_dir_xz,
        beam_power,
        lighthouse_angle,
    );
    let sky_uniform = build_sky_uniform(&weather);

    for (mut ocean_tf, mat_handle) in &mut ocean_q {
        ocean_tf.translation.x = (cam_pos.x * 0.5).round() * 2.0;
        ocean_tf.translation.z = (cam_pos.z * 0.5).round() * 2.0;
        if let Some(mut mat) = ocean_mats.get_mut(&mat_handle.0) {
            mat.params = ocean_uniform;
        }
    }

    for (mut sky_tf, mat_handle) in &mut sky_q {
        sky_tf.translation.x = cam_pos.x;
        sky_tf.translation.y = -6.0;
        sky_tf.translation.z = cam_pos.z;
        if let Some(mut mat) = sky_mats.get_mut(&mat_handle.0) {
            mat.params = sky_uniform;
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

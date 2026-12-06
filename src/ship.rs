use bevy::prelude::*;

use crate::{
    procedural_meshes::{
        ProceduralPalette, build_island_terrain_mesh, build_trawler_hull_mesh,
    },
    wave_field::{
        ABYSS_TRENCH_CENTER, ISLAND_CENTER, OceanWeather, PIER_DECK_HEIGHT, PIER_END, PIER_START,
        seabed_height,
    },
};

/// Core state & instruments of the Research/Fishing Trawler *Nautilus IV*.
#[derive(Component)]
pub struct ShipState {
    /// Engine throttle `-0.65` (reverse astern) .. `0.0` (neutral) .. `+1.0` (full ahead)
    pub throttle: f32,
    /// Rudder angle `-1.0` (hard port/left) .. `+1.0` (hard starboard/right)
    pub rudder: f32,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub deck_acceleration: Vec3,
    pub hull_integrity: f32,

    // Exploitation equipment
    pub winch_depth: f32,
    pub winch_target_depth: f32,
    pub winch_has_sample: bool,
    pub trawl_deployed: bool,
    pub searchlight_on: bool,
    pub searchlight_yaw: f32,
    pub searchlight_pitch: f32,
    pub foghorn_blast_timer: f32,
    pub sonar_ping_timer: f32,
}

impl Default for ShipState {
    fn default() -> Self {
        Self {
            throttle: 0.0,
            rudder: 0.0,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            deck_acceleration: Vec3::ZERO,
            hull_integrity: 100.0,
            winch_depth: 0.0,
            winch_target_depth: 0.0,
            winch_has_sample: false,
            trawl_deployed: false,
            searchlight_on: true,
            searchlight_yaw: 0.0,
            searchlight_pitch: -0.14,
            foghorn_blast_timer: 0.0,
            sonar_ping_timer: 0.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct ExploitationLedger {
    pub fish_caught_kg: f32,
    pub abyssal_specimens: u32,
    pub credits: u32,
    pub status_message: String,
    pub status_timer: f32,
}

impl ExploitationLedger {
    pub fn push_msg(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_timer = 5.5;
    }
}

#[derive(Component)]
pub struct HelmWheelVisual;

#[derive(Component)]
pub struct MastWindVane;

#[derive(Component)]
pub struct WinchDrumVisual;

#[derive(Component)]
pub struct BowSearchlight;

#[derive(Component)]
pub struct LighthouseBeacon;

pub struct ShipAndExploitationPlugin;

impl Plugin for ShipAndExploitationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExploitationLedger>()
            .add_systems(Startup, (spawn_trawler_ship, spawn_island_pier_and_lighthouse))
            .add_systems(
                Update,
                (
                    update_ship_exploitation_and_instruments,
                    animate_lighthouse_and_draw_cables,
                ),
            );
    }
}

/// Local height of the walkable ship deck (`y = 0.74` on main deck).
pub const SHIP_DECK_Y: f32 = 0.74;

fn spawn_trawler_ship(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let hull_mesh = meshes.add(build_trawler_hull_mesh());
    let deck_mesh = meshes.add(Cuboid::new(4.55, 0.14, 13.8));
    let cabin_wall_mesh = meshes.add(Cuboid::new(3.15, 2.15, 3.2));
    let cabin_roof_mesh = meshes.add(Cuboid::new(3.45, 0.16, 3.55));
    let windshield_mesh = meshes.add(Cuboid::new(2.85, 0.85, 0.12));
    let helm_post_mesh = meshes.add(Cylinder::new(0.10, 0.95));
    let wheel_torus_mesh = meshes.add(Torus::new(0.035, 0.36));
    let mast_mesh = meshes.add(Cylinder::new(0.09, 5.6));
    let yardarm_mesh = meshes.add(Cylinder::new(0.045, 2.8));
    let vane_mesh = meshes.add(Cuboid::new(0.05, 0.16, 0.72));
    let gantry_leg_mesh = meshes.add(Cylinder::new(0.085, 3.35));
    let gantry_bar_mesh = meshes.add(Cylinder::new(0.09, 3.4));
    let winch_drum_mesh = meshes.add(Cylinder::new(0.32, 1.15));
    let searchlight_housing = meshes.add(Cylinder::new(0.20, 0.42));

    let ship_entity = commands
        .spawn((
            Name::new("ResearchTrawler_NautilusIV"),
            Mesh3d(hull_mesh),
            MeshMaterial3d(palette.hull_steel.clone()),
            Transform::from_xyz(0.0, 0.25, 0.0),
            ShipState::default(),
        ))
        .id();

    commands.entity(ship_entity).with_children(|ship| {
        // Main wooden deck planking
        ship.spawn((
            Mesh3d(deck_mesh),
            MeshMaterial3d(palette.wet_deck_wood.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y - 0.07, 0.2),
        ));

        // Forward Wheelhouse / Bridge Superstructure (open rear doorway so sailor sees helm clearly!)
        ship.spawn((
            Mesh3d(cabin_wall_mesh),
            MeshMaterial3d(palette.cabin_paint.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.95, -3.15),
        ));
        ship.spawn((
            Mesh3d(cabin_roof_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 2.08, -3.10),
        ));
        ship.spawn((
            Mesh3d(windshield_mesh),
            MeshMaterial3d(palette.cabin_glass.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.38, -4.78),
        ));

        // Exterior Aft Bridge Helm Station (right on the raised quarterdeck behind wheelhouse so full visibility in 1st & 3rd person!)
        ship.spawn((
            Mesh3d(helm_post_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.48, -1.15),
        ));
        ship.spawn((
            Mesh3d(wheel_torus_mesh),
            MeshMaterial3d(palette.wet_deck_wood.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.02, -1.02)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - 0.22)),
            HelmWheelVisual,
        ));

        // Radar & Navigation Mast + Real-Time Wind Vane
        ship.spawn((
            Mesh3d(mast_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 3.6, -2.8),
        ));
        ship.spawn((
            Mesh3d(yardarm_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 5.4, -2.8)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        ship.spawn((
            Mesh3d(vane_mesh),
            MeshMaterial3d(palette.beacon_glow.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 6.55, -2.8),
            MastWindVane,
        ));

        // Port (Red) & Starboard (Green) Maritime Navigation Lights + Warm Deck Work Light
        ship.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.16, 0.12),
                intensity: 9_500.0,
                range: 18.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-1.75, SHIP_DECK_Y + 1.9, -3.2),
        ));
        ship.spawn((
            PointLight {
                color: Color::srgb(0.12, 1.0, 0.32),
                intensity: 9_500.0,
                range: 18.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(1.75, SHIP_DECK_Y + 1.9, -3.2),
        ));
        ship.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.78, 0.48),
                intensity: 26_000.0,
                range: 16.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, SHIP_DECK_Y + 2.35, 1.8),
        ));

        // High-Powered Aimable Bow Searchlight (`SpotLight` piercing fog & storm night)
        ship.spawn((
            Mesh3d(searchlight_housing),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.65, -7.15)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
        ship.spawn((
            SpotLight {
                color: Color::srgb(0.95, 0.96, 1.0),
                intensity: 1_450_000.0,
                range: 165.0,
                outer_angle: 0.44,
                inner_angle: 0.20,
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.75, -7.45)
                .looking_at(Vec3::new(0.0, -2.5, -42.0), Vec3::Y),
            BowSearchlight,
        ));

        // Stern A-Frame Exploitation Gantry & Heavy Abyssal Winch Drum
        ship.spawn((
            Mesh3d(gantry_leg_mesh.clone()),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(-1.55, SHIP_DECK_Y + 1.55, 6.25)
                .with_rotation(Quat::from_rotation_x(-0.22)),
        ));
        ship.spawn((
            Mesh3d(gantry_leg_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(1.55, SHIP_DECK_Y + 1.55, 6.25)
                .with_rotation(Quat::from_rotation_x(-0.22)),
        ));
        ship.spawn((
            Mesh3d(gantry_bar_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 3.08, 6.62)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        ship.spawn((
            Mesh3d(winch_drum_mesh),
            MeshMaterial3d(palette.hull_red_antifoul.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.42, 4.55)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            WinchDrumVisual,
        ));
    });
}

fn spawn_island_pier_and_lighthouse(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    // 1. Coastal Granite Outpost Island & Underwater Shoals Mesh
    let island_mesh = meshes.add(build_island_terrain_mesh());
    commands.spawn((
        Name::new("RockyOutpostIsland"),
        Mesh3d(island_mesh),
        MeshMaterial3d(palette.island_terrain.clone()),
        Transform::IDENTITY,
    ));

    // 2. Wooden Mooring Pier extending from rocky shore into deep docking channel
    let pier_vec = PIER_END - PIER_START;
    let pier_len = pier_vec.length();
    let pier_mid = (PIER_START + PIER_END) * 0.5;
    let pier_yaw = pier_vec.x.atan2(pier_vec.y);

    let walkway_mesh = meshes.add(Cuboid::new(4.2, 0.28, pier_len + 5.0));
    commands.spawn((
        Name::new("MooringPierDeck"),
        Mesh3d(walkway_mesh),
        MeshMaterial3d(palette.wet_deck_wood.clone()),
        Transform::from_xyz(pier_mid.x, PIER_DECK_HEIGHT - 0.14, pier_mid.y)
            .with_rotation(Quat::from_rotation_y(pier_yaw)),
    ));

    // Timber pilings & dock bollards along pier
    let piling_mesh = meshes.add(Cylinder::new(0.20, 11.0));
    let bollard_mesh = meshes.add(Cylinder::new(0.16, 0.55));
    let dir_norm = pier_vec.normalize();
    let perp = Vec2::new(dir_norm.y, -dir_norm.x);
    for step in 0..=6 {
        let t = step as f32 / 6.0;
        let base_xz = PIER_START.lerp(PIER_END, t);
        for side in [-1.75_f32, 1.75_f32] {
            let p_xz = base_xz + perp * side;
            commands.spawn((
                Mesh3d(piling_mesh.clone()),
                MeshMaterial3d(palette.wet_deck_wood.clone()),
                Transform::from_xyz(p_xz.x, PIER_DECK_HEIGHT - 5.2, p_xz.y),
            ));
            if step % 2 == 0 {
                commands.spawn((
                    Mesh3d(bollard_mesh.clone()),
                    MeshMaterial3d(palette.rusted_iron.clone()),
                    Transform::from_xyz(p_xz.x, PIER_DECK_HEIGHT + 0.25, p_xz.y),
                ));
            }
        }
    }

    // Warm Dockside Harbor Lantern at Pier Head (`PIER_END`) so player can spot the pier even in thick storm fog!
    let lantern_post = meshes.add(Cylinder::new(0.08, 3.2));
    let lantern_bulb = meshes.add(Sphere::new(0.24));
    commands.spawn((
        Mesh3d(lantern_post),
        MeshMaterial3d(palette.rusted_iron.clone()),
        Transform::from_xyz(PIER_END.x, PIER_DECK_HEIGHT + 1.6, PIER_END.y),
    ));
    commands.spawn((
        Mesh3d(lantern_bulb),
        MeshMaterial3d(palette.beacon_glow.clone()),
        Transform::from_xyz(PIER_END.x, PIER_DECK_HEIGHT + 3.25, PIER_END.y),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.76, 0.36),
            intensity: 95_000.0,
            range: 48.0,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(PIER_END.x, PIER_DECK_HEIGHT + 3.25, PIER_END.y),
    ));

    // 3. Stone Coastal Lighthouse on Island Summit + Rotating High-Intensity Beacon
    let summit_y = seabed_height(ISLAND_CENTER.x, ISLAND_CENTER.y);
    let tower_mesh = meshes.add(Cylinder::new(2.35, 13.5));
    let gallery_mesh = meshes.add(Cylinder::new(2.85, 0.45));
    let lantern_glass = meshes.add(Cylinder::new(1.75, 2.4));
    let dome_mesh = meshes.add(Sphere::new(1.85));

    commands.spawn((
        Name::new("IslandLighthouseTower"),
        Mesh3d(tower_mesh),
        MeshMaterial3d(palette.lighthouse_stone.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 6.4, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(gallery_mesh),
        MeshMaterial3d(palette.rusted_iron.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 13.2, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(lantern_glass),
        MeshMaterial3d(palette.beacon_glow.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 14.5, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(dome_mesh),
        MeshMaterial3d(palette.hull_red_antifoul.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 15.8, ISLAND_CENTER.y),
    ));

    // Rotating Lighthouse SpotLight sweeping the horizon
    commands.spawn((
        Name::new("LighthouseRotatingBeacon"),
        SpotLight {
            color: Color::srgb(1.0, 0.90, 0.62),
            intensity: 4_200_000.0,
            range: 280.0,
            outer_angle: 0.36,
            inner_angle: 0.14,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 14.6, ISLAND_CENTER.y)
            .looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::Y),
        LighthouseBeacon,
    ));
}

fn update_ship_exploitation_and_instruments(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<OceanWeather>,
    mut ledger: ResMut<ExploitationLedger>,
    mut ship_q: Query<(&Transform, &mut ShipState)>,
    mut wheel_q: Query<&mut Transform, (With<HelmWheelVisual>, Without<ShipState>, Without<MastWindVane>, Without<WinchDrumVisual>, Without<BowSearchlight>)>,
    mut vane_q: Query<&mut Transform, (With<MastWindVane>, Without<ShipState>, Without<HelmWheelVisual>, Without<WinchDrumVisual>, Without<BowSearchlight>)>,
    mut drum_q: Query<&mut Transform, (With<WinchDrumVisual>, Without<ShipState>, Without<HelmWheelVisual>, Without<MastWindVane>, Without<BowSearchlight>)>,
    mut light_q: Query<(&mut SpotLight, &mut Transform), (With<BowSearchlight>, Without<ShipState>, Without<HelmWheelVisual>, Without<MastWindVane>, Without<WinchDrumVisual>)>,
) {
    let dt = time.delta_secs();
    if ledger.status_timer > 0.0 {
        ledger.status_timer = (ledger.status_timer - dt).max(0.0);
    }

    let Some((ship_tf, mut ship)) = ship_q.iter_mut().next() else {
        return;
    };

    ship.foghorn_blast_timer = (ship.foghorn_blast_timer - dt).max(0.0);
    ship.sonar_ping_timer = (ship.sonar_ping_timer - dt).max(0.0);

    // Toggle Bow Searchlight (`L`) & aim slightly (`J`/`M` or automatic scan)
    if keys.just_pressed(KeyCode::KeyL) {
        ship.searchlight_on = !ship.searchlight_on;
    }
    if keys.pressed(KeyCode::BracketLeft) {
        ship.searchlight_yaw = (ship.searchlight_yaw + dt * 0.9).clamp(-0.85, 0.85);
    }
    if keys.pressed(KeyCode::BracketRight) {
        ship.searchlight_yaw = (ship.searchlight_yaw - dt * 0.9).clamp(-0.85, 0.85);
    }

    // Active Sonar Ping (`R`) & Maritime Foghorn (`G`)
    if keys.just_pressed(KeyCode::KeyR) {
        ship.sonar_ping_timer = 1.6;
        let bed = seabed_height(ship_tf.translation.x, ship_tf.translation.z);
        ledger.push_msg(format!(
            "Échosondeur actif : profondeur sous quille {:.1} m",
            (-bed).max(0.0)
        ));
    }
    if keys.just_pressed(KeyCode::KeyG) {
        ship.foghorn_blast_timer = 2.4;
        ledger.push_msg("Corne de brume activée — onde acoustique envoyée dans la brume");
    }

    // Pelagic Trawl Net Toggle (`T`)
    if keys.just_pressed(KeyCode::KeyT) {
        ship.trawl_deployed = !ship.trawl_deployed;
        if ship.trawl_deployed {
            ledger.push_msg("Chalut pélagique déployé (-12 m) : naviguez à travers les bancs de poissons");
        } else {
            ledger.push_msg("Chalut pélagique relevé sur le pont");
        }
    }

    // Abyssal Exploitation Winch (`F` toggles deep dive to seabed / haul up; `Z` / `X` manual cable control)
    let local_bed_depth = (-seabed_height(ship_tf.translation.x, ship_tf.translation.z) - 1.5).max(0.0);
    if keys.just_pressed(KeyCode::KeyF) {
        if ship.winch_target_depth < 2.0 {
            ship.winch_target_depth = local_bed_depth.clamp(8.0, 130.0);
            ledger.push_msg(format!(
                "Treuil abyssal en descente vers {:.0} m...",
                ship.winch_target_depth
            ));
        } else {
            ship.winch_target_depth = 0.0;
            ledger.push_msg("Remontée du câble de prélèvement abyssal...");
        }
    }
    if keys.pressed(KeyCode::KeyZ) {
        ship.winch_target_depth = (ship.winch_target_depth + dt * 16.0).min(130.0);
    }
    if keys.pressed(KeyCode::KeyX) {
        ship.winch_target_depth = (ship.winch_target_depth - dt * 16.0).max(0.0);
    }

    let prev_depth = ship.winch_depth;
    let diff = ship.winch_target_depth - ship.winch_depth;
    if diff.abs() > 0.05 {
        let step = diff.signum() * (dt * 11.5).min(diff.abs());
        ship.winch_depth = (ship.winch_depth + step).min(local_bed_depth.max(1.0));
    }

    // Check if Abyssal Cage reached the deep seabed or trench floor to collect specimen!
    if !ship.winch_has_sample && ship.winch_depth > 14.0 && (local_bed_depth - ship.winch_depth).abs() < 3.5 {
        ship.winch_has_sample = true;
        let in_abyss = Vec2::new(ship_tf.translation.x, ship_tf.translation.z)
            .distance(ABYSS_TRENCH_CENTER)
            < 145.0;
        if in_abyss {
            ledger.push_msg("PRÉLÈVEMENT ABYSSAL RARE CAPTURÉ (-100m+) ! Remontez le treuil [F] — ATTENTION AU SONAR !");
        } else {
            ledger.push_msg("Échantillon benthique verrouillé dans la nasse ! Remontez le treuil [F]");
        }
    }

    // Deliver specimen when winch returns to surface deck!
    if ship.winch_has_sample && ship.winch_depth < 1.2 && prev_depth >= 1.2 {
        ship.winch_has_sample = false;
        let in_abyss = Vec2::new(ship_tf.translation.x, ship_tf.translation.z)
            .distance(ABYSS_TRENCH_CENTER)
            < 155.0;
        let reward = if in_abyss { 450 } else { 140 };
        ledger.abyssal_specimens += 1;
        ledger.credits += reward;
        let total_specimens = ledger.abyssal_specimens;
        ledger.push_msg(format!(
            "Spécimen hissé à bord ! +{} crédits (Total spécimens : {})",
            reward, total_specimens
        ));
    }

    // Unload catch & repair hull when docked near the Wooden Mooring Pier (`U`)
    let pier_dist = Vec2::new(ship_tf.translation.x, ship_tf.translation.z).distance(PIER_END);
    if keys.just_pressed(KeyCode::KeyU) && pier_dist < 24.0 {
        let fish_val = (ledger.fish_caught_kg * 3.5) as u32;
        ledger.credits += fish_val;
        ledger.fish_caught_kg = 0.0;
        ship.hull_integrity = 100.0;
        ledger.push_msg(format!(
            "Avant-poste du Phare : cargaison vendue (+{} cr.) & coque réparée à 100% !",
            fish_val
        ));
    }

    // Update diegetic wheel, wind vane, winch drum, and bow searchlight
    for mut wtf in &mut wheel_q {
        wtf.rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - 0.22)
            * Quat::from_rotation_y(ship.rudder * 2.2);
    }
    let ship_rot_inv = ship_tf.rotation.inverse();
    let local_wind = ship_rot_inv * Vec3::new(weather.wind_dir.x, 0.0, weather.wind_dir.y);
    let vane_yaw = local_wind.x.atan2(local_wind.z);
    for mut vtf in &mut vane_q {
        vtf.rotation = Quat::from_rotation_y(vane_yaw);
    }
    if (ship.winch_depth - prev_depth).abs() > 0.001 {
        for mut dtf in &mut drum_q {
            dtf.rotation *= Quat::from_rotation_x((ship.winch_depth - prev_depth) * 2.5);
        }
    }
    for (mut sl, mut sl_tf) in &mut light_q {
        sl.intensity = if ship.searchlight_on { 1_450_000.0 } else { 0.0 };
        sl_tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            ship.searchlight_yaw,
            ship.searchlight_pitch,
            0.0,
        );
    }
}

fn animate_lighthouse_and_draw_cables(
    time: Res<Time>,
    mut beacon_q: Query<&mut Transform, With<LighthouseBeacon>>,
    ship_q: Query<(&Transform, &ShipState), Without<LighthouseBeacon>>,
    mut gizmos: Gizmos,
) {
    let t = time.elapsed_secs();
    for mut btf in &mut beacon_q {
        let angle = t * 0.65;
        let pos = btf.translation;
        let target = pos + Vec3::new(angle.cos() * 90.0, -14.0, angle.sin() * 90.0);
        *btf = Transform::from_translation(pos).looking_at(target, Vec3::Y);
    }

    // Draw taut steel winch cable & submerged sampling cage + pelagic trawl warps behind stern!
    if let Some((ship_tf, ship)) = ship_q.iter().next() {
        let gantry_sheave =
            ship_tf.translation + ship_tf.rotation * Vec3::new(0.0, SHIP_DECK_Y + 3.05, 6.62);

        if ship.winch_depth > 0.25 {
            // Slight hydrodynamic cable lag opposite ship velocity
            let lag = -ship.linear_velocity * (ship.winch_depth * 0.045).min(3.5);
            let cage_pos = gantry_sheave + Vec3::NEG_Y * ship.winch_depth + lag;
            gizmos.line(
                gantry_sheave,
                cage_pos,
                Color::srgb(0.62, 0.66, 0.70),
            );
            let cage_col = if ship.winch_has_sample {
                Color::srgb(0.20, 0.95, 0.62)
            } else {
                Color::srgb(0.88, 0.64, 0.18)
            };
            gizmos.cube(
                Transform::from_translation(cage_pos).with_scale(Vec3::new(0.95, 1.15, 0.95)),
                cage_col,
            );
        }

        if ship.trawl_deployed {
            let port_warp =
                ship_tf.translation + ship_tf.rotation * Vec3::new(-1.5, SHIP_DECK_Y + 1.2, 6.4);
            let stbd_warp =
                ship_tf.translation + ship_tf.rotation * Vec3::new(1.5, SHIP_DECK_Y + 1.2, 6.4);
            let fwd = ship_tf.forward().as_vec3();
            let net_center = ship_tf.translation - fwd * 18.5 + Vec3::NEG_Y * 7.5;
            let right = ship_tf.right().as_vec3();
            gizmos.line(port_warp, net_center - right * 2.4, Color::srgb(0.55, 0.58, 0.52));
            gizmos.line(stbd_warp, net_center + right * 2.4, Color::srgb(0.55, 0.58, 0.52));
            gizmos.sphere(Isometry3d::from_translation(net_center), 2.2, Color::srgba(0.55, 0.72, 0.65, 0.55));
        }
    }
}

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    procedural_meshes::{
        FloatingExternalBuoy, ProceduralPalette, build_island_terrain_mesh, build_trawler_hull_mesh,
    },
    wave_field::{
        ABYSS_TRENCH_CENTER, ISLAND_CENTER, OceanWeather, PIER_DECK_HEIGHT, PIER_END, PIER_START,
        seabed_height,
    },
};

/// Core state & instruments of the Research/Fishing Trawler *Nautilus IV*.
#[derive(Component)]
pub struct ShipState {
    pub throttle: f32,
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
            searchlight_pitch: -0.11,
            foghorn_blast_timer: 0.0,
            sonar_ping_timer: 0.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct ExploitationLedger {
    pub fish_caught_kg: f32,
    pub total_fish_caught_ever_kg: f32,
    pub abyssal_specimens: u32,
    pub max_winch_depth_reached: f32,
    pub pier_deliveries: u32,
    pub credits: u32,
    pub contract_stage: u32,
    pub status_message: String,
    pub status_timer: f32,
}

impl ExploitationLedger {
    pub fn push_msg(&mut self, msg: impl Into<String>) {
        self.status_message = msg.into();
        self.status_timer = 5.8;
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
pub struct SearchlightVolumetricCone;

#[derive(Component)]
pub struct FlickeringShipLamp {
    pub base_intensity: f32,
    pub phase_seed: f32,
}

#[derive(Component)]
pub struct LighthouseBeacon;

#[derive(Component)]
pub struct FloatingSignalBuoy {
    pub anchor_xz: Vec2,
    pub is_abyss_warning: bool,
    pub phase_offset: f32,
    pub light_entity: Entity,
}

pub struct ShipAndExploitationPlugin;

impl Plugin for ShipAndExploitationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ExploitationLedger>().add_systems(
            Update,
            (
                update_ship_exploitation_and_instruments,
                animate_lighthouse_buoys_and_cables,
            )
                .run_if(crate::loading::is_game_ready),
        );
    }
}

/// Local height of the walkable ship deck (`y = 0.74` on main deck).
pub const SHIP_DECK_Y: f32 = 0.74;
/// Local helm standing position inside the hollow riveted wheelhouse.
pub const HELM_STAND_LOCAL_POS: Vec3 = Vec3::new(0.0, SHIP_DECK_Y, -2.30);

pub(crate) fn spawn_trawler_ship(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let hull_mesh = meshes.add(build_trawler_hull_mesh());
    let deck_mesh = meshes.add(Cuboid::new(4.55, 0.14, 13.8));

    // Hollow Riveted Old-Steel Wheelhouse parts (`z = -3.88 .. -1.22`, `width = 3.22`)
    let front_apron_mesh = meshes.add(Cuboid::new(3.22, 0.98, 0.12));
    let side_apron_mesh = meshes.add(Cuboid::new(0.12, 0.98, 2.66));
    let rear_panel_mesh = meshes.add(Cuboid::new(0.92, 2.18, 0.12));
    let pillar_mesh = meshes.add(Cuboid::new(0.11, 1.24, 0.11));
    let cabin_roof_mesh = meshes.add(Cuboid::new(3.52, 0.15, 3.05));
    let roof_visor_mesh = meshes.add(Cuboid::new(3.46, 0.08, 0.42));
    let front_glass_mesh = meshes.add(Cuboid::new(3.06, 1.14, 0.05));
    let side_glass_mesh = meshes.add(Cuboid::new(0.05, 1.14, 2.48));

    // Bridge console, CRT radar, brass compass & helm wheel
    let console_desk_mesh = meshes.add(Cuboid::new(2.75, 0.42, 0.52));
    let crt_box_mesh = meshes.add(Cuboid::new(0.54, 0.42, 0.36));
    let crt_screen_mesh = meshes.add(Cuboid::new(0.44, 0.32, 0.03));
    let compass_dome_mesh = meshes.add(Sphere::new(0.14));
    let helm_post_mesh = meshes.add(Cylinder::new(0.09, 0.98));
    let wheel_torus_mesh = meshes.add(Torus::new(0.038, 0.36));
    let spoke_mesh = meshes.add(Cylinder::new(0.018, 0.68));

    // Smokestack, rails, lifebuoys, mast & stern gantry
    let stack_mesh = meshes.add(Cylinder::new(0.26, 3.45));
    let stack_cap_mesh = meshes.add(Cylinder::new(0.31, 0.24));
    let rail_bar_mesh = meshes.add(Cylinder::new(0.032, 8.2));
    let stanchion_mesh = meshes.add(Cylinder::new(0.035, 0.92));
    let lifebuoy_mesh = meshes.add(Torus::new(0.085, 0.28));
    let lamp_bulb_mesh = meshes.add(Sphere::new(0.11));
    let nav_bulb_mesh = meshes.add(Sphere::new(0.09));

    let mast_mesh = meshes.add(Cylinder::new(0.09, 5.6));
    let yardarm_mesh = meshes.add(Cylinder::new(0.045, 2.9));
    let vane_mesh = meshes.add(Cuboid::new(0.05, 0.16, 0.72));
    let gantry_leg_mesh = meshes.add(Cylinder::new(0.095, 3.45));
    let gantry_bar_mesh = meshes.add(Cylinder::new(0.10, 3.45));
    let winch_drum_mesh = meshes.add(Cylinder::new(0.34, 1.20));
    let searchlight_housing = meshes.add(Cylinder::new(0.22, 0.46));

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
        // Main weathered wood/metal deck planking
        ship.spawn((
            Mesh3d(deck_mesh),
            MeshMaterial3d(palette.wet_deck_wood.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y - 0.07, 0.2),
        ));

        // --- HOLLOW RIVETED OLD-METAL WHEELHOUSE (Full 360° glass visibility!) ---
        // Lower steel bulkheads
        ship.spawn((
            Mesh3d(front_apron_mesh),
            MeshMaterial3d(palette.cabin_rusted_plate.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.49, -3.88),
        ));
        for side in [-1.56_f32, 1.56] {
            ship.spawn((
                Mesh3d(side_apron_mesh.clone()),
                MeshMaterial3d(palette.cabin_rusted_plate.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 0.49, -2.55),
            ));
        }
        // Rear doorway flanking walls (wide 1.38m open entrance at center!)
        for side in [-1.15_f32, 1.15] {
            ship.spawn((
                Mesh3d(rear_panel_mesh.clone()),
                MeshMaterial3d(palette.cabin_rusted_plate.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 1.09, -1.22),
            ));
        }
        // Riveted window frame mullions / pillars
        for &(px, pz) in &[
            (-1.55_f32, -3.86_f32),
            (-0.54, -3.86),
            (0.54, -3.86),
            (1.55, -3.86),
            (-1.55, -2.55),
            (1.55, -2.55),
        ] {
            ship.spawn((
                Mesh3d(pillar_mesh.clone()),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(px, SHIP_DECK_Y + 1.58, pz),
            ));
        }
        // Corroded steel wheelhouse roof & storm brow visor
        ship.spawn((
            Mesh3d(cabin_roof_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 2.22, -2.58),
        ));
        ship.spawn((
            Mesh3d(roof_visor_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 2.13, -4.18)
                .with_rotation(Quat::from_rotation_x(0.24)),
        ));

        // Panoramic translucent glass windows
        ship.spawn((
            Mesh3d(front_glass_mesh),
            MeshMaterial3d(palette.cabin_glass.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.55, -3.88),
            NotShadowCaster,
        ));
        for side in [-1.56_f32, 1.56] {
            ship.spawn((
                Mesh3d(side_glass_mesh.clone()),
                MeshMaterial3d(palette.cabin_glass.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 1.55, -2.55),
                NotShadowCaster,
            ));
        }

        // Interior Bridge Console + Glowing Green CRT Radar + Brass Compass
        ship.spawn((
            Mesh3d(console_desk_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.82, -3.55),
        ));
        ship.spawn((
            Mesh3d(crt_box_mesh),
            MeshMaterial3d(palette.cabin_rusted_plate.clone()),
            Transform::from_xyz(-0.68, SHIP_DECK_Y + 1.18, -3.52)
                .with_rotation(Quat::from_rotation_y(-0.22)),
        ));
        ship.spawn((
            Mesh3d(crt_screen_mesh),
            MeshMaterial3d(palette.crt_radar_screen.clone()),
            Transform::from_xyz(-0.64, SHIP_DECK_Y + 1.18, -3.33)
                .with_rotation(Quat::from_rotation_y(-0.22)),
        ));
        ship.spawn((
            Mesh3d(compass_dome_mesh),
            MeshMaterial3d(palette.tarnished_brass.clone()),
            Transform::from_xyz(0.62, SHIP_DECK_Y + 1.08, -3.48),
        ));

        // Ship's Helm Pedestal & Spoked Brass/Wood Wheel inside the wheelhouse
        ship.spawn((
            Mesh3d(helm_post_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 0.49, -2.98),
        ));
        ship.spawn((
            Mesh3d(wheel_torus_mesh),
            MeshMaterial3d(palette.tarnished_brass.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.05, -2.85)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2 - 0.22)),
            HelmWheelVisual,
        ))
        .with_children(|wheel| {
            for k in 0..3 {
                wheel.spawn((
                    Mesh3d(spoke_mesh.clone()),
                    MeshMaterial3d(palette.tarnished_brass.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(
                        (k as f32 / 3.0) * std::f32::consts::PI,
                    )),
                ));
            }
        });

        // Heavy Rusted Diesel Exhaust Smokestack & Lifebuoys on cabin flanks
        ship.spawn((
            Mesh3d(stack_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(-1.26, SHIP_DECK_Y + 2.45, -0.95)
                .with_rotation(Quat::from_rotation_x(0.08)),
        ));
        ship.spawn((
            Mesh3d(stack_cap_mesh),
            MeshMaterial3d(palette.hull_red_antifoul.clone()),
            Transform::from_xyz(-1.26, SHIP_DECK_Y + 4.12, -0.82)
                .with_rotation(Quat::from_rotation_x(0.08)),
        ));
        for side in [-1.65_f32, 1.65] {
            ship.spawn((
                Mesh3d(lifebuoy_mesh.clone()),
                MeshMaterial3d(palette.hull_red_antifoul.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 0.72, -2.20)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
        }

        // Aft Deck Rusted Iron Guardrails
        for side in [-2.08_f32, 2.08] {
            ship.spawn((
                Mesh3d(rail_bar_mesh.clone()),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 0.88, 2.3)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
            for st in 0..5 {
                let sz = -1.2 + st as f32 * 1.85;
                ship.spawn((
                    Mesh3d(stanchion_mesh.clone()),
                    MeshMaterial3d(palette.rusted_iron.clone()),
                    Transform::from_xyz(side, SHIP_DECK_Y + 0.45, sz),
                ));
            }
        }

        // Radar & Navigation Mast + Real-Time Wind Vane
        ship.spawn((
            Mesh3d(mast_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 3.8, -2.65),
        ));
        ship.spawn((
            Mesh3d(yardarm_mesh),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 5.5, -2.65)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
        ship.spawn((
            Mesh3d(vane_mesh),
            MeshMaterial3d(palette.beacon_glow.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 6.68, -2.65),
            MastWindVane,
        ));

        // Port (Red) & Starboard (Green) Navigation Beacons with Emissive Bulbs
        ship.spawn((
            Mesh3d(nav_bulb_mesh.clone()),
            MeshMaterial3d(palette.nav_red_glow.clone()),
            Transform::from_xyz(-1.78, SHIP_DECK_Y + 2.15, -3.10),
        ));
        ship.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.16, 0.12),
                intensity: 18_000.0,
                range: 22.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-1.82, SHIP_DECK_Y + 2.15, -3.10),
        ));

        ship.spawn((
            Mesh3d(nav_bulb_mesh),
            MeshMaterial3d(palette.nav_green_glow.clone()),
            Transform::from_xyz(1.78, SHIP_DECK_Y + 2.15, -3.10),
        ));
        ship.spawn((
            PointLight {
                color: Color::srgb(0.14, 1.0, 0.36),
                intensity: 18_000.0,
                range: 22.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(1.82, SHIP_DECK_Y + 2.15, -3.10),
        ));

        // 3 Caged Warm Sodium Work Lamps illuminating Bow, Wheelhouse & Aft Deck (flicker during anomalies!)
        let sodium_spots = [
            // Foredeck floodlight
            (Vec3::new(0.0, SHIP_DECK_Y + 2.35, -4.15), 65_000.0, 26.0, 1.1),
            // Wheelhouse interior eerie amber-green instrument bounce
            (Vec3::new(0.0, SHIP_DECK_Y + 2.02, -2.60), 22_000.0, 10.0, 2.7),
            // Aft gantry deck sodium work lamp
            (Vec3::new(0.0, SHIP_DECK_Y + 2.95, 4.65), 78_000.0, 28.0, 4.3),
        ];
        for (lpos, base_int, rng, seed) in sodium_spots {
            ship.spawn((
                Mesh3d(lamp_bulb_mesh.clone()),
                MeshMaterial3d(palette.sodium_lamp_glow.clone()),
                Transform::from_translation(lpos),
            ));
            ship.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.74, 0.38),
                    intensity: base_int,
                    range: rng,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(lpos - Vec3::Y * 0.08),
                FlickeringShipLamp {
                    base_intensity: base_int,
                    phase_seed: seed,
                },
            ));
        }

        // High-Powered Aimable Bow Searchlight + Atmospheric Volumetric Light Cone!
        ship.spawn((
            Mesh3d(searchlight_housing),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.62, -7.15)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));
        ship.spawn((
            SpotLight {
                color: Color::srgb(0.96, 0.96, 1.0),
                intensity: 2_200_000.0,
                range: 185.0,
                outer_angle: 0.46,
                inner_angle: 0.22,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, SHIP_DECK_Y + 1.72, -7.42)
                .looking_at(Vec3::new(0.0, -2.5, -46.0), Vec3::Y),
            BowSearchlight,
        ))
        .with_children(|beam_parent| {
            beam_parent.spawn((
                Mesh3d(palette.volumetric_cone_mesh.clone()),
                MeshMaterial3d(palette.volumetric_searchlight_beam.clone()),
                Transform::from_xyz(0.0, 0.0, -0.25).with_scale(Vec3::new(13.5, 11.5, 86.0)),
                NotShadowCaster,
                SearchlightVolumetricCone,
            ));
        });

        // Stern A-Frame Exploitation Gantry & Heavy Abyssal Winch Drum
        for side in [-1.55_f32, 1.55] {
            ship.spawn((
                Mesh3d(gantry_leg_mesh.clone()),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(side, SHIP_DECK_Y + 1.55, 6.25)
                    .with_rotation(Quat::from_rotation_x(-0.22)),
            ));
        }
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

pub(crate) fn spawn_island_pier_and_lighthouse(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    // 1. Coastal Granite Outpost Island & Smooth Underwater Shelf
    let island_mesh = meshes.add(build_island_terrain_mesh());
    commands.spawn((
        Name::new("RockyOutpostIsland"),
        Mesh3d(island_mesh),
        MeshMaterial3d(palette.island_terrain.clone()),
        Transform::IDENTITY,
    ));

    // 2. Wooden Mooring Pier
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

    // Warm Dockside Harbor Lanterns along Pier
    let lantern_post = meshes.add(Cylinder::new(0.08, 3.3));
    let lantern_bulb = meshes.add(Sphere::new(0.25));
    for &t_pos in &[0.0_f32, 0.55, 1.0] {
        let lxz = PIER_START.lerp(PIER_END, t_pos);
        commands.spawn((
            Mesh3d(lantern_post.clone()),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(lxz.x, PIER_DECK_HEIGHT + 1.65, lxz.y),
        ));
        commands.spawn((
            Mesh3d(lantern_bulb.clone()),
            MeshMaterial3d(palette.beacon_glow.clone()),
            Transform::from_xyz(lxz.x, PIER_DECK_HEIGHT + 3.32, lxz.y),
        ));
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.74, 0.36),
                intensity: 125_000.0,
                range: 54.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(lxz.x, PIER_DECK_HEIGHT + 3.32, lxz.y),
        ));
    }

    // 3. Stone Coastal Lighthouse on Island Summit + Dual Volumetric Rotating Beacon!
    let summit_y = seabed_height(ISLAND_CENTER.x, ISLAND_CENTER.y);
    let tower_mesh = meshes.add(Cylinder::new(2.45, 14.2));
    let gallery_mesh = meshes.add(Cylinder::new(2.95, 0.48));
    let lantern_glass = meshes.add(Cylinder::new(1.85, 2.5));
    let dome_mesh = meshes.add(Sphere::new(1.95));

    commands.spawn((
        Name::new("IslandLighthouseTower"),
        Mesh3d(tower_mesh),
        MeshMaterial3d(palette.lighthouse_stone.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 6.7, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(gallery_mesh),
        MeshMaterial3d(palette.rusted_iron.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 13.8, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(lantern_glass),
        MeshMaterial3d(palette.beacon_glow.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 15.1, ISLAND_CENTER.y),
    ));
    commands.spawn((
        Mesh3d(dome_mesh),
        MeshMaterial3d(palette.hull_red_antifoul.clone()),
        Transform::from_xyz(ISLAND_CENTER.x, summit_y + 16.5, ISLAND_CENTER.y),
    ));

    // Rotating Lighthouse SpotLight + Dramatic Volumetric Light Shaft sweeping the sea & fog!
    commands
        .spawn((
            Name::new("LighthouseRotatingBeacon"),
            SpotLight {
                color: Color::srgb(1.0, 0.88, 0.56),
                intensity: 6_500_000.0,
                range: 340.0,
                outer_angle: 0.38,
                inner_angle: 0.15,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(ISLAND_CENTER.x, summit_y + 15.1, ISLAND_CENTER.y)
                .looking_at(Vec3::new(0.0, 2.0, 0.0), Vec3::Y),
            LighthouseBeacon,
        ))
        .with_children(|lh| {
            // Primary forward volumetric light cone
            lh.spawn((
                Mesh3d(palette.volumetric_cone_mesh.clone()),
                MeshMaterial3d(palette.volumetric_lighthouse_beam.clone()),
                Transform::from_xyz(0.0, 0.0, -1.2).with_scale(Vec3::new(26.0, 20.0, 210.0)),
                NotShadowCaster,
            ));
            // Secondary counter-beam (180 deg classic Fresnel lens lighthouse sweep!)
            lh.spawn((
                Mesh3d(palette.volumetric_cone_mesh.clone()),
                MeshMaterial3d(palette.volumetric_lighthouse_beam.clone()),
                Transform::from_xyz(0.0, 0.0, 1.2)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                    .with_scale(Vec3::new(22.0, 17.0, 175.0)),
                NotShadowCaster,
            ));
        });

    // 4. Floating Glowing Marine Navigation Buoys (Channel to Pier + Abyssal Trench Danger Perimeter!)
    let buoy_float_mesh = meshes.add(Cylinder::new(0.75, 1.15));
    let buoy_tower_mesh = meshes.add(Cone::new(0.52, 2.35));
    let buoy_beacon_mesh = meshes.add(Sphere::new(0.24));

    let buoy_defs: [(Vec2, bool); 7] = [
        // Safe Harbor Channel Buoys (Warm Amber) leading from spawn directly to Island Pier
        (Vec2::new(26.0, 22.0), false),
        (Vec2::new(48.0, 42.0), false),
        (Vec2::new(68.0, 60.0), false),
        // Abyssal Trench Warning Buoys (Blood-Crimson Strobe) leading into the Deep Trench
        (Vec2::new(-58.0, -52.0), true),
        (Vec2::new(-118.0, -108.0), true),
        (Vec2::new(-174.0, -162.0), true),
        (Vec2::new(-228.0, -182.0), true),
    ];

    for (idx, (bxz, is_abyss)) in buoy_defs.into_iter().enumerate() {
        let glow_mat = if is_abyss {
            palette.buoy_crimson_glow.clone()
        } else {
            palette.buoy_amber_glow.clone()
        };
        let light_col = if is_abyss {
            Color::srgb(1.0, 0.14, 0.18)
        } else {
            Color::srgb(1.0, 0.72, 0.22)
        };

        let mut light_e = Entity::PLACEHOLDER;
        let buoy_e = commands
            .spawn((
                Name::new(format!("FloatingMarineBuoy_{idx}")),
                Mesh3d(buoy_float_mesh.clone()),
                MeshMaterial3d(if is_abyss {
                    palette.hull_red_antifoul.clone()
                } else {
                    palette.rusted_iron.clone()
                }),
                Transform::from_xyz(bxz.x, 0.0, bxz.y),
            ))
            .with_children(|b| {
                b.spawn((
                    Mesh3d(buoy_tower_mesh.clone()),
                    MeshMaterial3d(palette.rusted_iron.clone()),
                    Transform::from_xyz(0.0, 1.45, 0.0),
                ));
                b.spawn((
                    Mesh3d(buoy_beacon_mesh.clone()),
                    MeshMaterial3d(glow_mat),
                    Transform::from_xyz(0.0, 2.72, 0.0),
                ));
                light_e = b
                    .spawn((
                        PointLight {
                            color: light_col,
                            intensity: 75_000.0,
                            range: 42.0,
                            shadow_maps_enabled: false,
                            ..default()
                        },
                        Transform::from_xyz(0.0, 2.85, 0.0),
                    ))
                    .id();
            })
            .id();

        commands.entity(buoy_e).insert(FloatingSignalBuoy {
            anchor_xz: bxz,
            is_abyss_warning: is_abyss,
            phase_offset: idx as f32 * 1.37,
            light_entity: light_e,
        });
    }

    // 5. Eerie Distant Silhouettes in the Sea Mist: Jagged Abyssal Monolith Spires & Half-Sunken Derelict Wreck!
    let spire_mesh = meshes.add(Cone::new(7.5, 34.0));
    let monoliths = [
        (Vec3::new(-165.0, 7.0, -135.0), Vec3::new(1.1, 1.25, 0.9), 0.16),
        (Vec3::new(-248.0, 10.5, -215.0), Vec3::new(1.5, 1.65, 1.3), -0.14),
        (Vec3::new(-195.0, 5.5, -242.0), Vec3::new(0.95, 1.15, 1.1), 0.22),
    ];
    for (i, (mpos, mscale, tilt)) in monoliths.into_iter().enumerate() {
        commands.spawn((
            Name::new(format!("AbyssalMonolithSpire_{i}")),
            Mesh3d(spire_mesh.clone()),
            MeshMaterial3d(palette.lighthouse_stone.clone()),
            Transform::from_translation(mpos)
                .with_rotation(Quat::from_rotation_z(tilt) * Quat::from_rotation_x(tilt * 0.6))
                .with_scale(mscale),
        ));
    }

    // Half-sunken rusted derelict hull & crooked masts impaled on a shallow reef at (-108, 38)
    let wreck_hull = meshes.add(Cuboid::new(5.2, 3.2, 18.5));
    let wreck_mast = meshes.add(Cylinder::new(0.14, 11.5));
    let wreck_yard = meshes.add(Cylinder::new(0.07, 4.4));
    commands
        .spawn((
            Name::new("DerelictRustShipwreck"),
            Mesh3d(wreck_hull),
            MeshMaterial3d(palette.rusted_iron.clone()),
            Transform::from_xyz(-108.0, 0.35, 38.0).with_rotation(
                Quat::from_euler(EulerRot::YXZ, 0.75, -0.24, 0.42),
            ),
        ))
        .with_children(|w| {
            w.spawn((
                Mesh3d(wreck_mast.clone()),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(0.0, 5.2, -3.5),
            ));
            w.spawn((
                Mesh3d(wreck_yard),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(0.0, 8.4, -3.5)
                    .with_rotation(Quat::from_rotation_z(1.35)),
            ));
            w.spawn((
                Mesh3d(wreck_mast),
                MeshMaterial3d(palette.rusted_iron.clone()),
                Transform::from_xyz(0.0, 4.1, 4.2)
                    .with_rotation(Quat::from_rotation_x(-0.18)),
            ));
        });
}

fn update_ship_exploitation_and_instruments(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<OceanWeather>,
    mut ledger: ResMut<ExploitationLedger>,
    mut ship_q: Query<(&Transform, &mut ShipState)>,
    mut wheel_q: Query<
        &mut Transform,
        (
            With<HelmWheelVisual>,
            Without<ShipState>,
            Without<MastWindVane>,
            Without<WinchDrumVisual>,
            Without<BowSearchlight>,
        ),
    >,
    mut vane_q: Query<
        &mut Transform,
        (
            With<MastWindVane>,
            Without<ShipState>,
            Without<HelmWheelVisual>,
            Without<WinchDrumVisual>,
            Without<BowSearchlight>,
        ),
    >,
    mut drum_q: Query<
        &mut Transform,
        (
            With<WinchDrumVisual>,
            Without<ShipState>,
            Without<HelmWheelVisual>,
            Without<MastWindVane>,
            Without<BowSearchlight>,
        ),
    >,
    mut light_q: Query<
        (&mut SpotLight, &mut Transform),
        (
            With<BowSearchlight>,
            Without<ShipState>,
            Without<HelmWheelVisual>,
            Without<MastWindVane>,
            Without<WinchDrumVisual>,
        ),
    >,
    mut cone_vis_q: Query<&mut Visibility, With<SearchlightVolumetricCone>>,
    mut sodium_q: Query<(&FlickeringShipLamp, &mut PointLight)>,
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

    if keys.just_pressed(KeyCode::KeyL) {
        ship.searchlight_on = !ship.searchlight_on;
    }
    if keys.pressed(KeyCode::BracketLeft) {
        ship.searchlight_yaw = (ship.searchlight_yaw + dt * 0.9).clamp(-0.85, 0.85);
    }
    if keys.pressed(KeyCode::BracketRight) {
        ship.searchlight_yaw = (ship.searchlight_yaw - dt * 0.9).clamp(-0.85, 0.85);
    }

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
        ledger.push_msg("Corne de brume activée — onde basse fréquence envoyée dans la brume");
    }

    if keys.just_pressed(KeyCode::KeyT) {
        ship.trawl_deployed = !ship.trawl_deployed;
        if ship.trawl_deployed {
            ledger.push_msg("Chalut pélagique déployé (-12 m) : traversez les bancs repérés au Sonar");
        } else {
            ledger.push_msg("Chalut pélagique relevé sur le pont arrière");
        }
    }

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
    if keys.pressed(KeyCode::KeyX) {
        ship.winch_target_depth = (ship.winch_target_depth - dt * 16.0).max(0.0);
    }

    let prev_depth = ship.winch_depth;
    let diff = ship.winch_target_depth - ship.winch_depth;
    if diff.abs() > 0.05 {
        let step = diff.signum() * (dt * 11.5).min(diff.abs());
        ship.winch_depth = (ship.winch_depth + step).min(local_bed_depth.max(1.0));
    }
    ledger.max_winch_depth_reached = ledger.max_winch_depth_reached.max(ship.winch_depth);

    if !ship.winch_has_sample && ship.winch_depth > 14.0 && (local_bed_depth - ship.winch_depth).abs() < 3.5 {
        ship.winch_has_sample = true;
        let in_abyss = Vec2::new(ship_tf.translation.x, ship_tf.translation.z)
            .distance(ABYSS_TRENCH_CENTER)
            < 145.0;
        if in_abyss {
            ledger.push_msg("SPÉCIMEN ABYSSAL CAPTURÉ (-100m+) ! Remontez le treuil [F] — ÉCHO MASSIF EN APPROCHE !");
        } else {
            ledger.push_msg("Échantillon benthique verrouillé dans la nasse ! Remontez le treuil [F]");
        }
    }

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
            "Spécimen hissé à bord ! +{} cr. (Total spécimens : {})",
            reward, total_specimens
        ));
    }

    let pier_dist = Vec2::new(ship_tf.translation.x, ship_tf.translation.z).distance(PIER_END);
    if keys.just_pressed(KeyCode::KeyU) && pier_dist < 26.0 {
        let fish_val = (ledger.fish_caught_kg * 4.0) as u32;
        let had_cargo = fish_val > 0 || ship.hull_integrity < 99.5;
        if had_cargo {
            ledger.credits += fish_val;
            ledger.fish_caught_kg = 0.0;
            ledger.pier_deliveries += 1;
            ship.hull_integrity = 100.0;
            ledger.push_msg(format!(
                "Ponton du Phare : cargaison livrée (+{} cr.) & tôles de coque ressoudées à 100 % !",
                fish_val
            ));
        } else {
            ledger.push_msg("Ponton du Phare : coque intacte et cale vide — partez chaluter [T] ou sonder la Fosse [F].");
        }
    }

    // Advance Contract Stage automatically with bonus payouts!
    if ledger.contract_stage == 0 && ledger.total_fish_caught_ever_kg >= 35.0 {
        ledger.contract_stage = 1;
        ledger.credits += 250;
        ledger.push_msg("CONTRAT I VALIDÉ (+250 cr.) ! Nouveau contrat : Sonder la Fosse Abyssale (> 85 m) au treuil [F]");
    } else if ledger.contract_stage == 1 && (ledger.abyssal_specimens >= 1 && ledger.max_winch_depth_reached >= 75.0) {
        ledger.contract_stage = 2;
        ledger.credits += 500;
        ledger.push_msg("CONTRAT II VALIDÉ (+500 cr.) ! Nouveau contrat : Rejoindre le Ponton du Phare et décharger [U]");
    } else if ledger.contract_stage == 2 && ledger.pier_deliveries >= 1 {
        ledger.contract_stage = 3;
        ledger.credits += 800;
        ledger.push_msg("CONTRAT III VALIDÉ (+800 cr.) ! Expédition accomplie — exploitation abyssale libre active.");
    }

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

    // Old-metal electrical generator hum & horror anomaly lamp sputtering / searchlight brownouts!
    let t = weather.time;
    let pwr = weather.power_blackout_factor;
    let anom = weather.anomaly_interference;
    for (lamp, mut pl) in &mut sodium_q {
        let subtle_hum = 0.94 + 0.06 * (t * 7.3 + lamp.phase_seed).sin();
        let horror_sputter = if anom > 0.12 {
            let glitch = ((t * 29.0 + lamp.phase_seed * 5.1).sin() * (t * 47.0).cos()).abs();
            1.0 - anom * 0.72 * glitch
        } else {
            1.0
        };
        pl.intensity = lamp.base_intensity * subtle_hum * horror_sputter * (0.25 + 0.75 * pwr);
    }

    let beam_active = ship.searchlight_on && pwr > 0.18;
    for (mut sl, mut sl_tf) in &mut light_q {
        sl.intensity = if ship.searchlight_on {
            2_200_000.0 * pwr
        } else {
            0.0
        };
        sl_tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            ship.searchlight_yaw,
            ship.searchlight_pitch,
            0.0,
        );
    }
    for mut cvis in &mut cone_vis_q {
        *cvis = if beam_active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

fn animate_lighthouse_buoys_and_cables(
    time: Res<Time>,
    weather: Res<OceanWeather>,
    mut beacon_q: Query<&mut Transform, (With<LighthouseBeacon>, Without<FloatingSignalBuoy>, Without<FloatingExternalBuoy>)>,
    mut buoys_q: Query<(&FloatingSignalBuoy, &mut Transform), (Without<LighthouseBeacon>, Without<FloatingExternalBuoy>)>,
    mut ext_buoys_q: Query<(&FloatingExternalBuoy, &mut Transform), (Without<LighthouseBeacon>, Without<FloatingSignalBuoy>)>,
    mut buoy_lights_q: Query<&mut PointLight>,
    ship_q: Query<(&Transform, &ShipState), (Without<LighthouseBeacon>, Without<FloatingSignalBuoy>, Without<FloatingExternalBuoy>)>,
    mut gizmos: Gizmos,
) {
    let t = time.elapsed_secs();
    for mut btf in &mut beacon_q {
        let angle = t * 0.65;
        let pos = btf.translation;
        let target = pos + Vec3::new(angle.cos() * 95.0, -13.0, angle.sin() * 95.0);
        *btf = Transform::from_translation(pos).looking_at(target, Vec3::Y);
    }

    // Float & pitch all marine signal buoys on the exact Gerstner wave field + strobe their lights!
    for (buoy, mut btf) in &mut buoys_q {
        let sample = weather.sample_water(buoy.anchor_xz.x, buoy.anchor_xz.y);
        btf.translation = Vec3::new(buoy.anchor_xz.x, sample.height - 0.12, buoy.anchor_xz.y);
        let tilt_axis = Vec3::Y.cross(sample.normal).normalize_or_zero();
        let tilt_ang = Vec3::Y.angle_between(sample.normal).min(0.42) * 0.72;
        if tilt_axis.length_squared() > 0.01 {
            btf.rotation = Quat::from_axis_angle(tilt_axis, tilt_ang);
        }

        if let Ok(mut pl) = buoy_lights_q.get_mut(buoy.light_entity) {
            let blink = if buoy.is_abyss_warning {
                // Urgent double-pulse crimson hazard strobe near the Abyssal Trench
                let cyc = (t * 1.35 + buoy.phase_offset).fract();
                if cyc < 0.14 || (0.24..0.36).contains(&cyc) {
                    1.35
                } else {
                    0.12
                }
            } else {
                // Steady breathing warm amber harbor channel guide
                0.55 + 0.55 * (t * 2.2 + buoy.phase_offset).sin().max(0.0)
            };
            pl.intensity = 82_000.0 * blink;
        }
    }

    for (ebuoy, mut etf) in &mut ext_buoys_q {
        let sample = weather.sample_water(ebuoy.anchor_xz.x, ebuoy.anchor_xz.y);
        etf.translation = Vec3::new(ebuoy.anchor_xz.x, sample.height - 0.10, ebuoy.anchor_xz.y);
        let tilt_axis = Vec3::Y.cross(sample.normal).normalize_or_zero();
        let tilt_ang = Vec3::Y.angle_between(sample.normal).min(0.38) * 0.65;
        if tilt_axis.length_squared() > 0.01 {
            etf.rotation = Quat::from_axis_angle(tilt_axis, tilt_ang);
        }
    }

    // Draw taut steel winch cable & submerged sampling cage + pelagic trawl warps behind stern!
    if let Some((ship_tf, ship)) = ship_q.iter().next() {
        let gantry_sheave =
            ship_tf.translation + ship_tf.rotation * Vec3::new(0.0, SHIP_DECK_Y + 3.05, 6.62);

        if ship.winch_depth > 0.25 {
            let lag = -ship.linear_velocity * (ship.winch_depth * 0.045).min(3.5);
            let cage_pos = gantry_sheave + Vec3::NEG_Y * ship.winch_depth + lag;
            gizmos.line(gantry_sheave, cage_pos, Color::srgb(0.66, 0.70, 0.74));
            let cage_col = if ship.winch_has_sample {
                Color::srgb(0.22, 0.96, 0.64)
            } else {
                Color::srgb(0.92, 0.66, 0.20)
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
            gizmos.line(port_warp, net_center - right * 2.4, Color::srgb(0.58, 0.60, 0.54));
            gizmos.line(stbd_warp, net_center + right * 2.4, Color::srgb(0.58, 0.60, 0.54));
            gizmos.sphere(
                Isometry3d::from_translation(net_center),
                2.2,
                Color::srgba(0.55, 0.74, 0.66, 0.55),
            );
        }
    }
}

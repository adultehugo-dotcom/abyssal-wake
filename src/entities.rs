use bevy::prelude::*;

use crate::{
    animation::SegmentedSpine,
    physics::{PhysicalShock, PhysicalShockQueue},
    procedural_meshes::ProceduralPalette,
    ship::{ExploitationLedger, ShipState},
    wave_field::{ABYSS_TRENCH_CENTER, ISLAND_CENTER, OceanWeather, seabed_height},
};

#[derive(Component)]
pub struct FishBoid {
    pub school_id: usize,
    pub velocity: Vec3,
    pub phase: f32,
}

#[derive(Resource)]
pub struct FishSchoolsState {
    pub centers: [Vec3; 4],
    pub densities: [f32; 4],
}

#[derive(Component)]
pub struct SeaTurtle {
    pub velocity: Vec3,
    pub swim_phase: f32,
    pub home_anchor: Vec2,
    pub fl_flipper: Entity,
    pub fr_flipper: Entity,
    pub rl_flipper: Entity,
    pub rr_flipper: Entity,
    pub head_entity: Entity,
}

#[derive(Component)]
pub struct AerialCreature {
    pub is_storm_entity: bool,
    pub orbit_center: Vec2,
    pub orbit_radius: f32,
    pub orbit_angle: f32,
    pub orbit_speed: f32,
    pub base_alt: f32,
    pub wing_phase: f32,
    pub left_wing: Entity,
    pub right_wing: Entity,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LeviathanPhase {
    DeepPatrol,
    SubHullPass,
    ToweringEmergence,
    DivingRetreat,
}

#[derive(Component)]
pub struct AbyssalLeviathan {
    pub phase: LeviathanPhase,
    pub phase_timer: f32,
    pub head_pos: Vec3,
    pub head_vel: Vec3,
    pub target_pos: Vec3,
    pub roar_triggered: bool,
    pub flippers: [Entity; 4],
}

#[derive(Resource)]
pub struct MaritimeHorrorDirector {
    pub event_cooldown: f32,
    pub event_counter: u32,
    pub blackout_timer: f32,
    pub fog_surge_timer: f32,
    pub ghost_blip_timer: f32,
    pub ghost_blip_xz: Vec2,
    pub active_alert_label: String,
}

impl Default for MaritimeHorrorDirector {
    fn default() -> Self {
        Self {
            event_cooldown: 19.0,
            event_counter: 0,
            blackout_timer: 0.0,
            fog_surge_timer: 0.0,
            ghost_blip_timer: 0.0,
            ghost_blip_xz: Vec2::splat(-999.0),
            active_alert_label: String::new(),
        }
    }
}

pub struct MarineEntitiesPlugin;

impl Plugin for MarineEntitiesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MaritimeHorrorDirector>()
            .insert_resource(FishSchoolsState {
                centers: [
                    Vec3::new(-46.0, -2.5, 38.0),
                    Vec3::new(-92.0, -3.2, 96.0),
                    Vec3::new(38.0, -2.2, -48.0),
                    Vec3::new(-145.0, -4.5, -110.0),
                ],
                densities: [1.0, 1.0, 1.0, 1.0],
            })
            .add_systems(
                Update,
                (
                    update_fish_boids_and_trawl,
                    update_sea_turtles,
                    update_aerial_entities,
                    update_leviathan_ai_and_segments,
                    update_maritime_horror_director,
                )
                    .run_if(crate::loading::is_game_ready),
            );
    }
}

pub(crate) fn spawn_fish_schools(mut commands: Commands, palette: Res<ProceduralPalette>, schools: Res<FishSchoolsState>) {
    // 144 3D pelagic fish across 4 cohesive schools (lightweight shared Mesh & StandardMaterial batching!)
    for school_id in 0..4 {
        let center = schools.centers[school_id];
        for i in 0..36 {
            let fi = (school_id * 36 + i) as f32;
            let ox = ((fi * 12.7).sin()) * 6.5;
            let oy = ((fi * 31.3).cos()) * 1.4;
            let oz = ((fi * 47.9).sin()) * 6.5;
            commands.spawn((
                Mesh3d(palette.fish_mesh.clone()),
                MeshMaterial3d(palette.fish_silver.clone()),
                Transform::from_translation(center + Vec3::new(ox, oy, oz))
                    .with_scale(Vec3::splat(0.75 + (i % 4) as f32 * 0.12)),
                FishBoid {
                    school_id,
                    velocity: Vec3::new(1.5, 0.0, 1.2),
                    phase: fi * 0.85,
                },
            ));
        }
    }
}

pub(crate) fn spawn_sea_turtles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let head_mesh = meshes.add(Sphere::new(0.14));
    let homes = [
        Vec2::new(36.0, 32.0),
        Vec2::new(62.0, 48.0),
        Vec2::new(-45.0, 52.0),
        Vec2::new(-78.0, 88.0),
        Vec2::new(48.0, -28.0),
    ];

    for (idx, home) in homes.into_iter().enumerate() {
        let mut fl = Entity::PLACEHOLDER;
        let mut fr = Entity::PLACEHOLDER;
        let mut rl = Entity::PLACEHOLDER;
        let mut rr = Entity::PLACEHOLDER;
        let mut hd = Entity::PLACEHOLDER;

        let root = commands
            .spawn((
                Name::new(format!("SeaTurtle_{idx}")),
                Mesh3d(palette.turtle_shell_mesh.clone()),
                MeshMaterial3d(palette.turtle_shell.clone()),
                Transform::from_xyz(home.x, -0.85, home.y).with_scale(Vec3::splat(1.25)),
            ))
            .with_children(|p| {
                hd = p
                    .spawn((
                        Mesh3d(head_mesh.clone()),
                        MeshMaterial3d(palette.turtle_flipper.clone()),
                        Transform::from_xyz(0.0, 0.06, -0.78).with_scale(Vec3::new(0.9, 0.8, 1.35)),
                    ))
                    .id();
                // Front-Left, Front-Right, Rear-Left, Rear-Right articulated flippers
                fr = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.turtle_flipper.clone()),
                        Transform::from_xyz(0.46, 0.02, -0.34),
                    ))
                    .id();
                fl = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.turtle_flipper.clone()),
                        Transform::from_xyz(-0.46, 0.02, -0.34)
                            .with_scale(Vec3::new(-1.0, 1.0, 1.0)),
                    ))
                    .id();
                rr = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.turtle_flipper.clone()),
                        Transform::from_xyz(0.34, -0.01, 0.52).with_scale(Vec3::splat(0.55)),
                    ))
                    .id();
                rl = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.turtle_flipper.clone()),
                        Transform::from_xyz(-0.34, -0.01, 0.52)
                            .with_scale(Vec3::new(-0.55, 0.55, 0.55)),
                    ))
                    .id();
            })
            .id();

        commands.entity(root).insert(SeaTurtle {
            velocity: Vec3::new(0.6, 0.0, -0.8),
            swim_phase: idx as f32 * 1.4,
            home_anchor: home,
            fl_flipper: fl,
            fr_flipper: fr,
            rl_flipper: rl,
            rr_flipper: rr,
            head_entity: hd,
        });
    }
}

pub(crate) fn spawn_aerial_entities(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let gull_body = meshes.add(Capsule3d::new(0.08, 0.36));
    let storm_body = meshes.add(Capsule3d::new(0.32, 2.2));

    // 10 Pelagic Seabirds wheeling over fishing banks & island coast
    for i in 0..10 {
        let fi = i as f32;
        let center = if i < 5 {
            Vec2::new(-68.0, 68.0)
        } else {
            ISLAND_CENTER + Vec2::new(-32.0, -24.0)
        };
        let mut lw = Entity::PLACEHOLDER;
        let mut rw = Entity::PLACEHOLDER;
        let e = commands
            .spawn((
                Mesh3d(gull_body.clone()),
                MeshMaterial3d(palette.seabird_feather.clone()),
                Transform::from_xyz(center.x, 14.0, center.y)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ))
            .with_children(|p| {
                rw = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.seabird_feather.clone()),
                        Transform::from_xyz(0.06, 0.0, 0.0).with_scale(Vec3::new(1.15, 0.5, 0.7)),
                    ))
                    .id();
                lw = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.seabird_feather.clone()),
                        Transform::from_xyz(-0.06, 0.0, 0.0).with_scale(Vec3::new(-1.15, 0.5, 0.7)),
                    ))
                    .id();
            })
            .id();

        commands.entity(e).insert(AerialCreature {
            is_storm_entity: false,
            orbit_center: center,
            orbit_radius: 16.0 + (i % 4) as f32 * 6.5,
            orbit_angle: fi * 0.65,
            orbit_speed: 0.42 + (i % 3) as f32 * 0.08,
            base_alt: 13.0 + (i % 4) as f32 * 3.0,
            wing_phase: fi * 1.3,
            left_wing: lw,
            right_wing: rw,
        });
    }

    // 3 Colossal Storm Sky Entities descending from low thunderclouds during squalls!
    for i in 0..3 {
        let fi = i as f32;
        let mut lw = Entity::PLACEHOLDER;
        let mut rw = Entity::PLACEHOLDER;
        let e = commands
            .spawn((
                Name::new(format!("StormSkyEntity_{i}")),
                Mesh3d(storm_body.clone()),
                MeshMaterial3d(palette.storm_entity_wing.clone()),
                Transform::from_xyz(0.0, 95.0, -120.0),
            ))
            .with_children(|p| {
                rw = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.storm_entity_wing.clone()),
                        Transform::from_xyz(0.25, 0.0, 0.0).with_scale(Vec3::new(6.8, 1.2, 3.2)),
                    ))
                    .id();
                lw = p
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.storm_entity_wing.clone()),
                        Transform::from_xyz(-0.25, 0.0, 0.0).with_scale(Vec3::new(-6.8, 1.2, 3.2)),
                    ))
                    .id();
            })
            .id();

        commands.entity(e).insert(AerialCreature {
            is_storm_entity: true,
            orbit_center: Vec2::new(-45.0, -55.0),
            orbit_radius: 48.0 + fi * 18.0,
            orbit_angle: fi * 2.1,
            orbit_speed: 0.28 + fi * 0.05,
            base_alt: 28.0 + fi * 6.5,
            wing_phase: fi * 1.9,
            left_wing: lw,
            right_wing: rw,
        });
    }
}

pub(crate) fn spawn_loch_ness_leviathan(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let seg_count = 28usize;
    let spacing = 1.08_f32;
    let start_head = Vec3::new(-135.0, -9.0, -125.0);

    let eye_mesh = meshes.add(Sphere::new(0.13));

    // Spawn sculpted cranium + glowing abyssal eyes
    let head_entity = commands
        .spawn((
            Name::new("LeviathanHead"),
            Mesh3d(palette.leviathan_head_mesh.clone()),
            MeshMaterial3d(palette.leviathan_skin.clone()),
            Transform::from_translation(start_head).with_scale(Vec3::splat(1.25)),
        ))
        .with_children(|h| {
            h.spawn((
                Mesh3d(eye_mesh.clone()),
                MeshMaterial3d(palette.leviathan_eye_glow.clone()),
                Transform::from_xyz(0.46, 0.20, -0.78),
            ));
            h.spawn((
                Mesh3d(eye_mesh),
                MeshMaterial3d(palette.leviathan_eye_glow.clone()),
                Transform::from_xyz(-0.46, 0.20, -0.78),
            ));
        })
        .id();

    let mut positions = Vec::with_capacity(seg_count);
    let mut velocities = Vec::with_capacity(seg_count);
    let mut radii = Vec::with_capacity(seg_count);
    let mut segment_entities = Vec::with_capacity(seg_count);
    let mut flippers = [Entity::PLACEHOLDER; 4];

    for i in 0..seg_count {
        let t = i as f32 / (seg_count - 1) as f32;
        // Anatomical Plesiosaur / Loch Ness body envelope:
        // Slender muscular long neck (`i = 0..8`) -> massive barrel torso (`i = 9..16`) -> tapering powerful tail (`i = 17..27`)
        let radius = if i < 8 {
            0.52 + (i as f32 / 8.0) * 0.42
        } else if i <= 16 {
            let barrel = 1.0 - (((i as f32 - 12.5) / 4.5).powi(2)) * 0.22;
            1.78 * barrel
        } else {
            let tail_t = (i - 16) as f32 / 11.0;
            1.38 * (1.0 - tail_t * 0.86)
        };

        let p = start_head + Vec3::new(0.0, 0.0, (i as f32 + 1.0) * spacing);
        positions.push(p);
        velocities.push(Vec3::ZERO);
        radii.push(radius);

        let seg_e = commands
            .spawn((
                Mesh3d(palette.leviathan_seg_mesh.clone()),
                MeshMaterial3d(palette.leviathan_skin.clone()),
                Transform::from_translation(p).with_scale(Vec3::new(radius, radius, 1.05)),
            ))
            .id();

        // Attach 4 giant Plesiosaur hydrofoil flippers to shoulder (`i == 9`) and pelvic (`i == 15`) segments!
        if i == 9 {
            commands.entity(seg_e).with_children(|s| {
                flippers[0] = s
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.leviathan_skin.clone()),
                        Transform::from_xyz(0.75, -0.25, 0.0).with_scale(Vec3::new(3.6, 1.4, 2.4)),
                    ))
                    .id();
                flippers[1] = s
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.leviathan_skin.clone()),
                        Transform::from_xyz(-0.75, -0.25, 0.0)
                            .with_scale(Vec3::new(-3.6, 1.4, 2.4)),
                    ))
                    .id();
            });
        } else if i == 15 {
            commands.entity(seg_e).with_children(|s| {
                flippers[2] = s
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.leviathan_skin.clone()),
                        Transform::from_xyz(0.68, -0.22, 0.0).with_scale(Vec3::new(2.7, 1.2, 1.9)),
                    ))
                    .id();
                flippers[3] = s
                    .spawn((
                        Mesh3d(palette.flipper_mesh.clone()),
                        MeshMaterial3d(palette.leviathan_skin.clone()),
                        Transform::from_xyz(-0.68, -0.22, 0.0)
                            .with_scale(Vec3::new(-2.7, 1.2, 1.9)),
                    ))
                    .id();
            });
        }

        segment_entities.push(seg_e);
        let _ = t;
    }

    commands.spawn((
        Name::new("AbyssalLeviathanController"),
        AbyssalLeviathan {
            phase: LeviathanPhase::DeepPatrol,
            phase_timer: 0.0,
            head_pos: start_head,
            head_vel: Vec3::new(3.0, 0.0, 2.0),
            target_pos: Vec3::new(-95.0, -6.0, -75.0),
            roar_triggered: false,
            flippers,
        },
        SegmentedSpine {
            positions,
            velocities,
            radii,
            segment_entities,
            head_entity,
            spacing,
            wave_phase: 0.0,
        },
    ));
}

fn update_fish_boids_and_trawl(
    time: Res<Time>,
    weather: Res<OceanWeather>,
    mut schools: ResMut<FishSchoolsState>,
    mut ledger: ResMut<ExploitationLedger>,
    ship_q: Query<(&Transform, &ShipState), Without<FishBoid>>,
    lev_q: Query<&AbyssalLeviathan>,
    mut boids_q: Query<(&mut Transform, &mut FishBoid)>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = weather.time;

    let (ship_pos, ship_fwd, ship_spd, trawling) = ship_q
        .iter()
        .next()
        .map(|(tf, st)| {
            (
                tf.translation,
                tf.forward().as_vec3(),
                st.linear_velocity.length(),
                st.trawl_deployed,
            )
        })
        .unwrap_or((Vec3::ZERO, Vec3::NEG_Z, 0.0, false));

    let lev_pos = lev_q
        .iter()
        .next()
        .map(|l| l.head_pos)
        .unwrap_or(Vec3::splat(-999.0));

    // Drift the 4 school centers in natural oceanic loops + check pelagic trawl net catch!
    let net_pos = ship_pos - ship_fwd * 18.5 + Vec3::NEG_Y * 6.5;
    for s_idx in 0..4 {
        let fs = s_idx as f32;
        let drift = Vec3::new((t * 0.14 + fs * 1.7).cos(), 0.0, (t * 0.11 + fs * 2.3).sin()) * 2.2;
        let mut c = schools.centers[s_idx] + drift * dt;
        // Keep away from dry island rock
        let bed = seabed_height(c.x, c.z);
        if bed > -8.0 {
            let away = (Vec2::new(c.x, c.z) - ISLAND_CENTER).normalize_or_zero();
            c.x += away.x * 8.0 * dt;
            c.z += away.y * 8.0 * dt;
        }
        let surface = weather.sample_water(c.x, c.z).height;
        c.y = surface - 2.4 - (t * 0.5 + fs).sin().abs() * 1.8;
        schools.centers[s_idx] = c;

        // Trawl harvesting when net passes near school at towing speed
        if trawling && ship_spd > 0.8 && c.distance(net_pos) < 22.0 && schools.densities[s_idx] > 0.2 {
            let catch_rate = dt * 6.8 * schools.densities[s_idx];
            ledger.fish_caught_kg += catch_rate;
            ledger.total_fish_caught_ever_kg += catch_rate;
            schools.densities[s_idx] = (schools.densities[s_idx] - dt * 0.04).max(0.25);
        } else {
            schools.densities[s_idx] = (schools.densities[s_idx] + dt * 0.01).min(1.0);
        }
    }

    for (mut tf, mut boid) in &mut boids_q {
        let goal = schools.centers[boid.school_id];
        let to_goal = goal - tf.translation;

        let mut steer = to_goal * 1.45;
        // Swirl orbit inside school
        steer += Vec3::new(-to_goal.z, 0.0, to_goal.x) * 0.85;

        // Flee ship bow wake
        let to_ship = tf.translation - ship_pos;
        let d_ship = to_ship.length();
        if d_ship < 14.0 {
            steer += to_ship.normalize_or_zero() * (14.0 - d_ship) * 2.8;
        }

        // Panic & leap if the Leviathan approaches!
        let to_lev = tf.translation - lev_pos;
        let d_lev = to_lev.length();
        if d_lev < 34.0 {
            steer += (to_lev.normalize_or_zero() + Vec3::Y * 0.35) * (34.0 - d_lev) * 3.5;
        }

        boid.velocity = (boid.velocity + steer * dt).clamp_length(2.4, 7.8);
        tf.translation += boid.velocity * dt;

        // Keep under wave surface (except brief panic leaps)
        let surf_y = weather.sample_water(tf.translation.x, tf.translation.z).height;
        if tf.translation.y > surf_y + 0.35 {
            boid.velocity.y -= 9.8 * dt;
        } else if tf.translation.y > surf_y - 0.35 && d_lev >= 34.0 {
            tf.translation.y = surf_y - 0.35;
            boid.velocity.y = boid.velocity.y.min(0.0);
        }

        boid.phase += dt * (8.0 + boid.velocity.length() * 2.4);
        let swim_yaw = (boid.phase).sin() * 0.16;
        let dir = boid.velocity.normalize_or_zero();
        if dir.length_squared() > 0.01 {
            tf.rotation = Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation * Quat::from_rotation_y(swim_yaw);
        }
    }
}

fn update_sea_turtles(
    time: Res<Time>,
    weather: Res<OceanWeather>,
    mut turtles_q: Query<(&mut Transform, &mut SeaTurtle)>,
    mut child_tf_q: Query<&mut Transform, Without<SeaTurtle>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (mut tf, mut turtle) in &mut turtles_q {
        turtle.swim_phase += dt * 2.15;
        let p = turtle.swim_phase;

        let to_home = Vec3::new(
            turtle.home_anchor.x - tf.translation.x,
            0.0,
            turtle.home_anchor.y - tf.translation.z,
        );
        let wander = Vec3::new((p * 0.23).cos(), 0.0, (p * 0.19).sin()) * 1.4;
        let desired_vel = (wander + to_home * 0.06).clamp_length(0.75, 1.85);
        turtle.velocity = turtle.velocity.lerp(desired_vel, (dt * 1.4).min(1.0));
        tf.translation.x += turtle.velocity.x * dt;
        tf.translation.z += turtle.velocity.z * dt;

        // Periodically surface to breathe in calm/swell seas!
        let surf_y = weather.sample_water(tf.translation.x, tf.translation.z).height;
        let breath_cycle = ((p * 0.18).sin() - 0.55).max(0.0);
        let target_y = surf_y - 1.15 + breath_cycle * 2.3;
        tf.translation.y = tf.translation.y.lerp(target_y, (dt * 2.2).min(1.0));

        let dir = turtle.velocity.normalize_or_zero();
        if dir.length_squared() > 0.01 {
            tf.rotation = Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation
                * Quat::from_rotation_x((p).sin() * 0.07);
        }

        // Realistic figure-8 hydrofoil flipper kinematics!
        let stroke = (p).sin();
        let feather = (p).cos();
        if let Ok(mut f_tf) = child_tf_q.get_mut(turtle.fr_flipper) {
            f_tf.rotation = Quat::from_euler(EulerRot::ZYX, stroke * 0.62, feather * 0.28, feather * 0.35);
        }
        if let Ok(mut f_tf) = child_tf_q.get_mut(turtle.fl_flipper) {
            f_tf.rotation = Quat::from_euler(EulerRot::ZYX, -stroke * 0.62, -feather * 0.28, feather * 0.35);
        }
        if let Ok(mut f_tf) = child_tf_q.get_mut(turtle.rr_flipper) {
            f_tf.rotation = Quat::from_rotation_y(0.35 + feather * 0.18);
        }
        if let Ok(mut f_tf) = child_tf_q.get_mut(turtle.rl_flipper) {
            f_tf.rotation = Quat::from_rotation_y(-0.35 - feather * 0.18);
        }
        if let Ok(mut h_tf) = child_tf_q.get_mut(turtle.head_entity) {
            h_tf.rotation = Quat::from_euler(
                EulerRot::YXZ,
                (p * 0.45).sin() * 0.28,
                breath_cycle * 0.35,
                0.0,
            );
        }
    }
}

fn update_aerial_entities(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<OceanWeather>,
    ship_q: Query<&Transform, (With<ShipState>, Without<AerialCreature>)>,
    mut creatures_q: Query<(&mut Transform, &mut AerialCreature)>,
    mut wing_tf_q: Query<&mut Transform, (Without<AerialCreature>, Without<ShipState>)>,
) {
    let dt = time.delta_secs().min(0.05);
    let ship_pos = ship_q
        .iter()
        .next()
        .map(|t| t.translation)
        .unwrap_or(Vec3::ZERO);

    let storm_active = weather.rain_intensity > 0.45;

    for (mut tf, mut cr) in &mut creatures_q {
        // Hotkey `F6` pulls the eerie Storm Sky Entities near the boat to inspect/experience them immediately!
        if cr.is_storm_entity && keys.just_pressed(KeyCode::F6) {
            cr.orbit_center = Vec2::new(ship_pos.x, ship_pos.z);
        }

        cr.orbit_angle += dt * cr.orbit_speed;
        cr.wing_phase += dt * if cr.is_storm_entity { 2.4 } else { 5.6 };

        if cr.is_storm_entity {
            // Storm Sky Entities descend out of the low clouds during storms, or retreat high into mist when calm
            let target_center = if storm_active {
                Vec2::new(ship_pos.x, ship_pos.z)
            } else {
                ABYSS_TRENCH_CENTER
            };
            cr.orbit_center = cr.orbit_center.lerp(target_center, dt * 0.35);
            let target_alt = if storm_active {
                cr.base_alt + (cr.orbit_angle * 2.0).sin() * 5.5
            } else {
                125.0
            };
            let next_pos = Vec3::new(
                cr.orbit_center.x + cr.orbit_angle.cos() * cr.orbit_radius,
                tf.translation.y.lerp(target_alt, (dt * 0.9).min(1.0)),
                cr.orbit_center.y + cr.orbit_angle.sin() * cr.orbit_radius,
            );
            let tangent = Vec3::new(-cr.orbit_angle.sin(), -0.06, cr.orbit_angle.cos()).normalize();
            tf.translation = next_pos;
            tf.rotation = Transform::IDENTITY.looking_to(tangent, Vec3::Y).rotation * Quat::from_rotation_z(0.28);
        } else {
            let next_pos = Vec3::new(
                cr.orbit_center.x + cr.orbit_angle.cos() * cr.orbit_radius,
                cr.base_alt + (cr.orbit_angle * 1.7).sin() * 2.2,
                cr.orbit_center.y + cr.orbit_angle.sin() * cr.orbit_radius,
            );
            let tangent = Vec3::new(-cr.orbit_angle.sin(), 0.0, cr.orbit_angle.cos()).normalize();
            tf.translation = next_pos;
            tf.rotation = Transform::IDENTITY.looking_to(tangent, Vec3::Y).rotation * Quat::from_rotation_z(0.32);
        }

        let flap = (cr.wing_phase).sin() * if cr.is_storm_entity { 0.58 } else { 0.48 };
        if let Ok(mut rw) = wing_tf_q.get_mut(cr.right_wing) {
            rw.rotation = Quat::from_rotation_z(flap);
        }
        if let Ok(mut lw) = wing_tf_q.get_mut(cr.left_wing) {
            lw.rotation = Quat::from_rotation_z(-flap);
        }
    }
}

/// Updates the 28-segment Loch Ness / Abyssal Leviathan AI, hydrodynamic wave disturbance,
/// and multi-segment spinal propagation!
fn update_leviathan_ai_and_segments(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut weather: ResMut<OceanWeather>,
    mut shock_q: ResMut<PhysicalShockQueue>,
    mut ledger: ResMut<ExploitationLedger>,
    ship_q: Query<(&Transform, &ShipState)>,
    mut lev_q: Query<(&mut AbyssalLeviathan, &mut SegmentedSpine)>,
    mut seg_tf_q: Query<&mut Transform, Without<ShipState>>,
) {
    let dt = time.delta_secs().min(0.05);
    let Some((ship_tf, ship)) = ship_q.iter().next() else {
        return;
    };
    let Some((mut lev, mut spine)) = lev_q.iter_mut().next() else {
        return;
    };

    let ship_pos = ship_tf.translation;
    let ship_fwd = ship_tf.forward().as_vec3();
    lev.phase_timer += dt;

    // Hotkey `F7` triggers an immediate Loch Ness Towering Emergence 32m off the bow for live testing/demo!
    if keys.just_pressed(KeyCode::F7) {
        let emerge_spot = ship_pos + ship_fwd * 32.0 + ship_tf.right().as_vec3() * 9.0;
        lev.head_pos = Vec3::new(emerge_spot.x, -4.5, emerge_spot.z);
        let spacing = spine.spacing;
        for (idx, p) in spine.positions.iter_mut().enumerate() {
            *p = lev.head_pos - ship_fwd * ((idx as f32 + 1.0) * spacing) + Vec3::NEG_Y * (idx as f32 * 0.25);
        }
        lev.phase = LeviathanPhase::ToweringEmergence;
        lev.phase_timer = 0.0;
        lev.roar_triggered = true;
        weather.disturbance_pos = Vec2::new(emerge_spot.x, emerge_spot.z);
        weather.disturbance_strength = 3.2;
        ledger.push_msg("ALERTE SONAR CRITIQUE : ENTITÉ MASSIVE ÉMERGE DEVANT L'ÉTRAVE !");
    }

    // Foghorn blast (`G`) + Searchlight (`L`) when Leviathan is close drives it back into the deep!
    let horiz_dist = Vec2::new(lev.head_pos.x - ship_pos.x, lev.head_pos.z - ship_pos.z).length();
    if ship.foghorn_blast_timer > 1.8 && horiz_dist < 58.0 && lev.phase != LeviathanPhase::DivingRetreat {
        lev.phase = LeviathanPhase::DivingRetreat;
        lev.phase_timer = 0.0;
        ledger.push_msg("L'onde de la corne de brume repousse le Léviathan vers les abysses !");
    }

    // AI State Machine
    match lev.phase {
        LeviathanPhase::DeepPatrol => {
            let night_pull = (1.0 - weather.daylight_factor) * 26.0;
            let curiosity_radius = if ship.winch_depth > 20.0 || weather.rain_intensity > 0.5 {
                44.0
            } else {
                (82.0 - night_pull).max(52.0)
            };
            let angle = weather.time * 0.18;
            let ship_xz = Vec2::new(ship_pos.x, ship_pos.z);
            let orbit_anchor = if ship.winch_depth > 20.0 || weather.daylight_factor < 0.35 {
                ship_xz
            } else {
                ship_xz.lerp(ABYSS_TRENCH_CENTER, 0.22)
            };
            let tx = orbit_anchor.x + angle.cos() * curiosity_radius;
            let tz = orbit_anchor.y + angle.sin() * curiosity_radius;
            let surf = weather.sample_water(tx, tz).height;
            let hump_skim = ((weather.time * 0.48).sin() - 0.25).max(0.0) * 5.0;
            lev.target_pos = Vec3::new(tx, surf - 3.9 + hump_skim, tz);

            let safe_near_pier = ship_xz.distance(crate::wave_field::PIER_END) < 32.0;
            if !safe_near_pier && lev.phase_timer > 24.0 && horiz_dist < 130.0 {
                lev.phase = LeviathanPhase::SubHullPass;
                lev.phase_timer = 0.0;
                ledger.push_msg("SONAR : MASSE BIOLOGIQUE COLOSSALE EN APPROCHE SOUS LA QUILLE — CORNE DE BRUME [G] !");
            }
        }
        LeviathanPhase::SubHullPass => {
            // Glides right beneath the ship's keel (`y = -6.5m`), rocking the vessel with displaced water!
            let pass_offset = ship_fwd * (18.0 - lev.phase_timer * 5.5);
            lev.target_pos = Vec3::new(
                ship_pos.x + pass_offset.x,
                -6.2,
                ship_pos.z + pass_offset.z,
            );
            if horiz_dist < 16.0 {
                weather.disturbance_pos = Vec2::new(lev.head_pos.x, lev.head_pos.z);
                weather.disturbance_strength = weather.disturbance_strength.max(2.35);
                if (lev.phase_timer - 3.2).abs() < dt * 1.2 {
                    shock_q.shocks.push(PhysicalShock {
                        world_impulse: Vec3::new(0.85, 1.1, -0.45),
                        severity: 0.95,
                        is_hull_scrape: false,
                    });
                }
            }
            if lev.phase_timer > 7.5 {
                lev.phase = LeviathanPhase::ToweringEmergence;
                lev.phase_timer = 0.0;
                lev.roar_triggered = true;
            }
        }
        LeviathanPhase::ToweringEmergence => {
            // Rises 32m off the bow, arching its long Loch Ness segmented neck 9.5m above the waves!
            let spot = ship_pos + ship_fwd * 31.0 + ship_tf.right().as_vec3() * 10.0;
            let surf = weather.sample_water(spot.x, spot.z).height;
            let sway = (lev.phase_timer * 1.35).sin() * 2.8;
            lev.target_pos = Vec3::new(
                spot.x + sway,
                surf + 9.2,
                spot.z + (lev.phase_timer * 0.9).cos() * 2.2,
            );
            weather.disturbance_pos = Vec2::new(spot.x, spot.z);
            weather.disturbance_strength = weather.disturbance_strength.max(1.9);

            if lev.phase_timer > 11.5 {
                lev.phase = LeviathanPhase::DivingRetreat;
                lev.phase_timer = 0.0;
            }
        }
        LeviathanPhase::DivingRetreat => {
            let away = (Vec2::new(lev.head_pos.x - ship_pos.x, lev.head_pos.z - ship_pos.z))
                .normalize_or_zero();
            lev.target_pos = Vec3::new(
                ship_pos.x + away.x * 135.0,
                -22.0,
                ship_pos.z + away.y * 135.0,
            );
            if lev.phase_timer > 14.0 {
                lev.phase = LeviathanPhase::DeepPatrol;
                lev.phase_timer = 0.0;
            }
        }
    }

    // Prevent swimming through dry island rock
    let target_bed = seabed_height(lev.target_pos.x, lev.target_pos.z);
    if target_bed > -7.0 {
        let push = (Vec2::new(lev.target_pos.x, lev.target_pos.z) - ISLAND_CENTER).normalize_or_zero();
        lev.target_pos.x = ISLAND_CENTER.x + push.x * 88.0;
        lev.target_pos.z = ISLAND_CENTER.y + push.y * 88.0;
    }

    // Smooth inertial steering of the head
    let max_speed = match lev.phase {
        LeviathanPhase::ToweringEmergence => 7.2,
        LeviathanPhase::SubHullPass => 11.5,
        LeviathanPhase::DivingRetreat => 12.5,
        LeviathanPhase::DeepPatrol => 6.8,
    };
    let desired = (lev.target_pos - lev.head_pos).clamp_length_max(max_speed);
    lev.head_vel = lev.head_vel.lerp(desired, (dt * 2.1).min(1.0));
    let head_step = lev.head_vel * dt;
    lev.head_pos += head_step;

    let swim_spd = lev.head_vel.length();
    spine.wave_phase += dt * (2.2 + swim_spd * 0.55);

    // Orient Head (during ToweringEmergence, locks eerie gaze directly onto the Ship/Player!)
    let head_look_dir = if lev.phase == LeviathanPhase::ToweringEmergence {
        (ship_pos + Vec3::Y * 2.2 - lev.head_pos).normalize_or_zero()
    } else {
        lev.head_vel.normalize_or_zero()
    };
    if let Ok(mut htf) = seg_tf_q.get_mut(spine.head_entity) {
        htf.translation = lev.head_pos;
        if head_look_dir.length_squared() > 0.01 {
            htf.rotation = Transform::IDENTITY.looking_to(head_look_dir, Vec3::Y).rotation;
        }
    }

    // Multi-Segment Follow-the-Leader + Hydrodynamic Travelling Wave + Neck S-Curve!
    let mut leader_pos = lev.head_pos;
    let seg_len = spine.positions.len();
    for i in 0..seg_len {
        let cur = spine.positions[i];
        let mut dir_to_prev = leader_pos - cur;
        let dist = dir_to_prev.length().max(1e-4);
        dir_to_prev /= dist;

        // Lateral & vertical biomechanical undulation increasing toward tail
        let body_ratio = i as f32 / seg_len as f32;
        let wave_amp = if lev.phase == LeviathanPhase::ToweringEmergence && i < 10 {
            0.06 // Neck held taut in S-curve above water
        } else {
            (0.08 + body_ratio * 0.42) * (0.4 + (swim_spd / 8.0).min(1.0))
        };
        let phase = spine.wave_phase - i as f32 * 0.46;
        let side_ortho = Vec3::new(-dir_to_prev.z, 0.0, dir_to_prev.x).normalize_or_zero();
        let lateral_wave = side_ortho * (phase.sin() * wave_amp * dt * 7.5);

        // During ToweringEmergence, torso segments (i >= 9) stay buoyant right at the wave surface!
        let mut solved = leader_pos - dir_to_prev * spine.spacing + lateral_wave;
        if lev.phase == LeviathanPhase::ToweringEmergence && i >= 9 {
            let surf_y = weather.sample_water(solved.x, solved.z).height - 0.65 - (i - 9) as f32 * 0.08;
            solved.y = solved.y.lerp(surf_y, (dt * 6.0).min(1.0));
            // Re-enforce exact vertebral spacing after buoyancy pull!
            let re_dir = (leader_pos - solved).normalize_or_zero();
            solved = leader_pos - re_dir * spine.spacing;
        }

        spine.velocities[i] = (solved - cur) / dt.max(1e-4);
        spine.positions[i] = solved;

        let seg_e = spine.segment_entities[i];
        let seg_r = spine.radii[i];
        if let Ok(mut stf) = seg_tf_q.get_mut(seg_e) {
            stf.translation = solved;
            let seg_fwd = (leader_pos - solved).normalize_or_zero();
            if seg_fwd.length_squared() > 0.01 {
                stf.rotation = Transform::IDENTITY.looking_to(seg_fwd, Vec3::Y).rotation;
            }
            stf.scale = Vec3::new(seg_r, seg_r, 1.05);
        }

        leader_pos = solved;
    }

    // Animate the 4 massive Plesiosaur hydrofoil flippers
    let flip_stroke = (spine.wave_phase * 0.65).sin();
    for (f_idx, &fe) in lev.flippers.iter().enumerate() {
        if let Ok(mut ftf) = seg_tf_q.get_mut(fe) {
            let sign = if f_idx % 2 == 0 { 1.0 } else { -1.0 };
            let phase_off = if f_idx >= 2 { -0.55 } else { 1.0 };
            ftf.rotation = Quat::from_rotation_z(sign * flip_stroke * 0.48 * phase_off);
        }
    }
}

/// Orchestrates frequent maritime horror events:
/// - Electrical generator surges & momentary searchlight/instrument blackouts when the Leviathan stalks close
/// - Creeping sea fog banks & eerie bioluminescent swells
/// - Phantom Sonar CRT contacts & metallic hull groans
fn update_maritime_horror_director(
    time: Res<Time>,
    mut director: ResMut<MaritimeHorrorDirector>,
    mut weather: ResMut<OceanWeather>,
    mut shock_q: ResMut<PhysicalShockQueue>,
    mut ledger: ResMut<ExploitationLedger>,
    ship_q: Query<(&Transform, &ShipState)>,
    mut lev_q: Query<&mut AbyssalLeviathan>,
) {
    let dt = time.delta_secs().min(0.05);
    let Some((ship_tf, ship)) = ship_q.iter().next() else {
        return;
    };
    let ship_xz = Vec2::new(ship_tf.translation.x, ship_tf.translation.z);
    let pier_dist = ship_xz.distance(crate::wave_field::PIER_END);
    let trench_dist = ship_xz.distance(ABYSS_TRENCH_CENTER);

    let lev_dist = lev_q
        .iter()
        .next()
        .map(|l| Vec2::new(l.head_pos.x, l.head_pos.z).distance(ship_xz))
        .unwrap_or(200.0);

    // 1. Proximity electromagnetic anomaly intensity (spikes when Leviathan < 75m or inside Abyssal Trench)
    let lev_prox = (1.0 - (lev_dist - 16.0) / 68.0).clamp(0.0, 1.0);
    let trench_prox = (1.0 - trench_dist / 170.0).clamp(0.0, 0.55);
    let target_anom = (lev_prox * 0.95 + trench_prox).clamp(0.0, 1.0);
    weather.anomaly_interference = weather
        .anomaly_interference
        .lerp(target_anom, (dt * 3.0).min(1.0));

    // Automatic brief searchlight stutter when Leviathan passes directly under hull (< 26m)!
    if lev_dist < 26.0 && director.blackout_timer <= 0.05 {
        director.blackout_timer = 1.65;
    }

    // 2. Periodic atmospheric horror events (every 18..30s out at sea, paused right at the safe Pier sanctuary)
    if pier_dist > 30.0 {
        let rate_mult = 1.0 + trench_prox * 0.65 + (1.0 - weather.daylight_factor) * 0.35;
        director.event_cooldown -= dt * rate_mult;
        if director.event_cooldown <= 0.0 {
            director.event_counter = director.event_counter.wrapping_add(1);
            let pseudo_rand = ((weather.time * 13.73).sin().abs()).fract();
            director.event_cooldown = 19.0 + pseudo_rand * 11.0;

            match director.event_counter % 4 {
                0 => {
                    // Electrical generator brownout & searchlight flicker
                    director.blackout_timer = 2.4;
                    shock_q.latest_hull_creak = 1.15;
                    director.active_alert_label = "SURTENSION GÉNÉRATRICE — INTERFÉRENCE MAGNÉTIQUE".into();
                    ledger.push_msg("ANOMALIE ÉLECTRIQUE : chute de tension sur le projecteur et la timonerie...");
                }
                1 => {
                    // Creeping abyssal fog surge + bioluminescence bloom
                    director.fog_surge_timer = 14.5;
                    director.active_alert_label = "NAPPE DE BRUME RAMPANTE & BIOLUMINESCENCE".into();
                    ledger.push_msg("Une brume glaciale rampe sur l'eau... des lueurs bioluminescentes montent des fonds.");
                }
                2 => {
                    // Phantom high-speed Sonar contact darting across the scope
                    director.ghost_blip_timer = 9.0;
                    let ang = weather.time * 2.1;
                    director.ghost_blip_xz = ship_xz + Vec2::new(ang.cos(), ang.sin()) * 115.0;
                    director.active_alert_label = "CONTACT SONAR NON IDENTIFIÉ — VITESSE ANORMALE".into();
                    ledger.push_msg("SONAR : Écho fantôme rapide détecté sous la thermocline !");
                }
                _ => {
                    // Draw Leviathan into an eerie close stalking pass if currently far in DeepPatrol
                    if let Some(mut lev) = lev_q.iter_mut().next() {
                        if lev.phase == LeviathanPhase::DeepPatrol {
                            let fwd3 = ship_tf.forward().as_vec3();
                            let fwd2 = Vec2::new(fwd3.x, fwd3.z).normalize_or_zero();
                            let side2 = Vec2::new(-fwd2.y, fwd2.x);
                            let spawn_xz = ship_xz + fwd2 * 52.0 + side2 * 24.0;
                            lev.head_pos = Vec3::new(spawn_xz.x, -7.5, spawn_xz.y);
                            lev.phase = LeviathanPhase::SubHullPass;
                            lev.phase_timer = 0.0;
                            director.blackout_timer = 1.9;
                            director.active_alert_label = "MASSE COLOSSALE SOUS LA COQUE — CORNE [G] !".into();
                            ledger.push_msg("ALERTE HYDROPHONE : Grondement métallique — quelque chose glisse sous le Nautilus IV !");
                        }
                    }
                }
            }
        }
    }

    // 3. Evaluate active timers (Power Blackout Stutter, Creeping Fog, Bioluminescence, Ghost Blip)
    if director.blackout_timer > 0.0 {
        director.blackout_timer = (director.blackout_timer - dt).max(0.0);
        let t = weather.time;
        // Realistic sputtering relay waveform: brief total cutouts (0.04) + dim brownout recoveries
        let relay_wave = (t * 23.0).sin() * (t * 37.0).cos();
        weather.power_blackout_factor = if relay_wave > 0.18 {
            0.05
        } else if relay_wave > -0.25 {
            0.35
        } else {
            0.88
        };
    } else {
        weather.power_blackout_factor = weather.power_blackout_factor.lerp(1.0, (dt * 6.0).min(1.0));
    }

    if director.fog_surge_timer > 0.0 {
        director.fog_surge_timer = (director.fog_surge_timer - dt).max(0.0);
        weather.creeping_fog_boost = weather.creeping_fog_boost.lerp(0.0044, (dt * 0.8).min(1.0));
        weather.bioluminescence = weather.bioluminescence.lerp(0.92, (dt * 1.1).min(1.0));
    } else {
        weather.creeping_fog_boost = weather.creeping_fog_boost.lerp(0.0, (dt * 0.5).min(1.0));
        let base_bio = 0.22 + (1.0 - weather.daylight_factor) * 0.45 + trench_prox * 0.40;
        weather.bioluminescence = weather.bioluminescence.lerp(base_bio.min(0.95), (dt * 0.8).min(1.0));
    }

    if director.ghost_blip_timer > 0.0 {
        director.ghost_blip_timer = (director.ghost_blip_timer - dt).max(0.0);
        // Ghost contact spirals unnaturally fast around the trawler before vanishing!
        let to_ship = (ship_xz - director.ghost_blip_xz).normalize_or_zero();
        let tangent = Vec2::new(-to_ship.y, to_ship.x);
        director.ghost_blip_xz += (to_ship * 11.0 + tangent * 24.0) * dt;
    } else {
        director.ghost_blip_xz = Vec2::splat(-9999.0);
        if director.blackout_timer <= 0.0 && director.fog_surge_timer <= 0.0 && weather.anomaly_interference < 0.25 {
            director.active_alert_label.clear();
        }
    }

    let _ = ship;
}


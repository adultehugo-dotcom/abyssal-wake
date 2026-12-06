use bevy::prelude::*;
use rapier3d::prelude::*;

use crate::{
    ship::ShipState,
    wave_field::{
        ISLAND_CENTER, OceanWeather, PIER_DECK_HEIGHT, PIER_END, PIER_START, seabed_height,
    },
};

#[inline]
pub fn to_rvec(v: Vec3) -> Vector {
    Vector::new(v.x, v.y, v.z)
}

#[inline]
pub fn from_rvec(v: Vector) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

#[inline]
pub fn from_rrot(r: &Rotation) -> Quat {
    let arr = [r.x, r.y, r.z, r.w];
    Quat::from_array(arr).normalize()
}

/// Physical shock / impulse event propagated to the Sailor's Active Ragdoll, camera shake, and hull creak audio.
#[derive(Clone, Copy, Debug)]
pub struct PhysicalShock {
    /// World-space impulse direction & magnitude (m/s equivalent body jolt)
    pub world_impulse: Vec3,
    /// Intensity in `0.0 ..= 2.0`
    pub severity: f32,
    pub is_hull_scrape: bool,
}

#[derive(Resource, Default)]
pub struct PhysicalShockQueue {
    pub shocks: Vec<PhysicalShock>,
    pub latest_hull_creak: f32,
}

#[derive(Resource)]
pub struct RapierSim {
    pub world: PhysicsWorld,
    pub ship_body: RigidBodyHandle,
}

pub struct PhysicsWorldPlugin;

impl Plugin for PhysicsWorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicalShockQueue::default())
            .add_systems(
                FixedUpdate,
                step_ship_hydrodynamics_and_rapier
                    .in_set(crate::animation::PhysicsStepSet)
                    .run_if(crate::loading::is_game_ready),
            );
    }
}

pub(crate) fn init_rapier_marine_world(mut commands: Commands) {
    let mut world = PhysicsWorld::default();
    world.gravity = Vector::new(0.0, -9.81, 0.0);
    world.integration_parameters.dt = 1.0 / 60.0;

    // 1. Static Coastal Island & Shoals Trimesh Collider around ISLAND_CENTER
    let span = 220.0_f32;
    let grid = 56usize;
    let mut verts = Vec::with_capacity((grid + 1) * (grid + 1));
    let mut tris = Vec::with_capacity(grid * grid * 2);
    for gz in 0..=grid {
        let dz = -span * 0.5 + (gz as f32 / grid as f32) * span;
        for gx in 0..=grid {
            let dx = -span * 0.5 + (gx as f32 / grid as f32) * span;
            let wx = ISLAND_CENTER.x + dx;
            let wz = ISLAND_CENTER.y + dz;
            verts.push(Vector::new(wx, seabed_height(wx, wz), wz));
        }
    }
    let row_len = (grid + 1) as u32;
    for gz in 0..grid as u32 {
        for gx in 0..grid as u32 {
            let i0 = gz * row_len + gx;
            let i1 = i0 + 1;
            let i2 = (gz + 1) * row_len + gx;
            let i3 = i2 + 1;
            tris.push([i0, i2, i1]);
            tris.push([i1, i2, i3]);
        }
    }
    if let Ok(trimesh) = ColliderBuilder::trimesh(verts, tris) {
        world.insert(
            RigidBodyBuilder::fixed(),
            trimesh.friction(0.8).restitution(0.15),
        );
    }

    // 2. Wooden Mooring Pier Collider (fender bumper along pier so trawler docks smoothly without climbing pier!)
    let pier_mid = (PIER_START + PIER_END) * 0.5;
    let pier_vec = PIER_END - PIER_START;
    let pier_len = pier_vec.length();
    let pier_yaw = pier_vec.x.atan2(pier_vec.y);
    world.insert(
        RigidBodyBuilder::fixed()
            .translation(Vector::new(pier_mid.x, PIER_DECK_HEIGHT - 1.2, pier_mid.y))
            .rotation(Vector::new(0.0, pier_yaw, 0.0)),
        ColliderBuilder::cuboid(2.25, 1.45, pier_len * 0.5 + 1.5)
            .friction(0.35)
            .restitution(0.20),
    );

    // 3. Research Trawler RigidBody (18,500 kg displacement vessel starting in open sea facing island/channel)
    let start_pos = Vector::new(0.0, 0.25, 0.0);
    let hull_collider = ColliderBuilder::cuboid(2.45, 1.25, 7.6)
        .density(145.0) // ~18.5 metric tons displacement
        .friction(0.25)
        .restitution(0.15);

    let (ship_body, _) = world.insert(
        RigidBodyBuilder::dynamic()
            .translation(start_pos)
            .linear_damping(0.32)
            .angular_damping(1.35)
            .can_sleep(false),
        hull_collider,
    );

    commands.insert_resource(RapierSim { world, ship_body });
}

/// 12 local hull buoyancy & hydrodynamic probe offsets `(local_pos, volume_weight)`
const HULL_PROBES: [(Vec3, f32); 12] = [
    // Bow stem & flared forebody
    (Vec3::new(0.0, -1.05, -7.2), 1.05),
    (Vec3::new(-1.75, -1.12, -4.6), 1.15),
    (Vec3::new(1.75, -1.12, -4.6), 1.15),
    // Midships port & starboard bilges (wide beam stability)
    (Vec3::new(-2.45, -1.18, -0.8), 1.35),
    (Vec3::new(2.45, -1.18, -0.8), 1.35),
    (Vec3::new(-2.40, -1.18, 2.6), 1.30),
    (Vec3::new(2.40, -1.18, 2.6), 1.30),
    // Stern quarters & transom
    (Vec3::new(-1.95, -1.08, 6.2), 1.15),
    (Vec3::new(1.95, -1.08, 6.2), 1.15),
    (Vec3::new(0.0, -1.02, 7.2), 0.95),
    // Deep ballast keel centerline
    (Vec3::new(0.0, -1.55, -2.0), 1.10),
    (Vec3::new(0.0, -1.55, 2.5), 1.10),
];

fn step_ship_hydrodynamics_and_rapier(
    time: Res<Time<Fixed>>,
    weather: Res<OceanWeather>,
    mut sim: ResMut<RapierSim>,
    mut shock_q: ResMut<PhysicalShockQueue>,
    mut ship_q: Query<(&mut Transform, &mut ShipState)>,
) {
    let dt = time.delta_secs();
    let ship_handle = sim.ship_body;

    let Some((mut ship_tf, mut ship_state)) = ship_q.iter_mut().next() else {
        return;
    };

    let prev_vel = ship_state.linear_velocity;

    {
        let rb = &mut sim.world.bodies[ship_handle];
        rb.reset_forces(false);
        rb.reset_torques(false);

        let pos = from_rvec(rb.translation());
        let rot = from_rrot(rb.rotation());
        let linvel = from_rvec(rb.linvel());
        let angvel = from_rvec(rb.angvel());
        let mass = rb.mass().max(4_000.0);

        let ship_fwd = (rot * Vec3::NEG_Z).normalize_or_zero();
        let ship_right = (rot * Vec3::X).normalize_or_zero();
        let ship_up = (rot * Vec3::Y).normalize_or_zero();

        // Total buoyancy calibrated so equilibrium draft rests right at y ≈ 0.0m
        let total_weight = mass * 9.81;
        let probe_weight_sum: f32 = HULL_PROBES.iter().map(|(_, w)| *w).sum();
        let unit_buoyancy = (total_weight * 2.05) / probe_weight_sum;

        let mut submerged_ratio_sum = 0.0_f32;
        let mut bow_slam_accum = 0.0_f32;

        for (idx, (local_p, w_factor)) in HULL_PROBES.iter().enumerate() {
            let world_p = pos + rot * *local_p;
            let sample = weather.sample_water(world_p.x, world_p.z);
            let depth = sample.height - world_p.y;

            if depth > 0.0 {
                // Smooth progressive immersion (0..1.45m)
                let sub = (depth / 1.18).clamp(0.0, 1.85);
                submerged_ratio_sum += sub.min(1.0);

                // Point velocity of hull probe relative to orbital wave water velocity
                let point_vel = linvel + angvel.cross(rot * *local_p);
                let rel_water_vel = point_vel - sample.velocity;

                // Hydrostatic Archimedes upward lift tilted slightly by wave surface slope (makes waves push & pitch the boat!)
                let wave_push_dir = Vec3::Y.lerp(sample.normal, 0.34).normalize();
                let vertical_damping = -rel_water_vel.y * mass * 0.42 * sub.min(1.2);
                let buoy_mag = (unit_buoyancy * *w_factor * sub + vertical_damping).max(0.0);
                let buoy_force = wave_push_dir * buoy_mag;

                rb.add_force_at_point(to_rvec(buoy_force), to_rvec(world_p), true);

                // Detect violent bow wave slam when bow stem plunges fast into a steep storm crest
                if idx == 0 && rel_water_vel.y < -3.1 && sample.foam_jacobian > 0.25 {
                    bow_slam_accum = (-rel_water_vel.y - 2.8) * 0.35;
                }
            }
        }

        let sub_fraction = (submerged_ratio_sum / HULL_PROBES.len() as f32).clamp(0.0, 1.0);

        // Anisotropic Keel & Hull Hydrodynamic Drag (low forward drag, very strong lateral keel grip!)
        if sub_fraction > 0.05 {
            let center_water = weather.sample_water(pos.x, pos.z);
            let rel_v = linvel - center_water.velocity * 0.55;

            let v_fwd = rel_v.dot(ship_fwd);
            let v_lat = rel_v.dot(ship_right);

            let drag_fwd = -ship_fwd * v_fwd * (mass * 0.24 + v_fwd.abs() * mass * 0.045) * sub_fraction;
            let drag_lat = -ship_right * v_lat * (mass * 2.85 + v_lat.abs() * mass * 0.55) * sub_fraction;

            rb.add_force(to_rvec(drag_fwd + drag_lat), true);

            // Metacentric Ballast Righting Torque (realistic heavy-keel recovery from big storm rolls)
            let tilt_axis = ship_up.cross(Vec3::Y);
            let righting_torque = tilt_axis * (mass * 26.5 * sub_fraction) - angvel * (mass * 4.8 * sub_fraction);
            rb.add_torque(to_rvec(righting_torque), true);
        }

        // Real Wind Force on Superstructure & Sail/Mast Rigging (causes windward leeway & heel in gales!)
        let apparent_wind = weather.wind_velocity_ms() - linvel;
        let wind_spd = apparent_wind.length();
        if wind_spd > 0.2 {
            let wind_dir = apparent_wind / wind_spd;
            // Beam-on wind catches more broadside cabin/mast area than head-on
            let broadside = ship_right.dot(wind_dir).abs();
            let eff_area = 11.0 + broadside * 22.0;
            let aero_force = wind_dir * (0.61 * eff_area * wind_spd * wind_spd);
            let center_of_effort = pos + ship_up * 2.85;
            rb.add_force_at_point(to_rvec(aero_force), to_rvec(center_of_effort), true);
        }

        // Diesel Marine Engine Propeller Thrust + Stern Rudder Hydrodynamic Torque
        if sub_fraction > 0.12 {
            let max_thrust = mass * 3.85;
            // Deploying the heavy abyssal winch or trawl net creates realistic drag on the vessel
            let gear_drag = 1.0 - (ship_state.winch_depth / 140.0) * 0.22 - if ship_state.trawl_deployed { 0.24 } else { 0.0 };
            let thrust = ship_fwd * (ship_state.throttle * max_thrust * gear_drag.clamp(0.45, 1.0));
            let prop_pos = pos - ship_fwd * 7.2 - ship_up * 0.85;
            rb.add_force_at_point(to_rvec(thrust), to_rvec(prop_pos), true);

            // Rudder torque scales with water flow across the rudder blade + propeller wash!
            let fwd_speed = linvel.dot(ship_fwd);
            let flow_effectiveness = (fwd_speed.abs() * 0.26 + ship_state.throttle.abs() * 0.65).clamp(0.08, 2.2);
            let reverse_sign = if fwd_speed < -0.35 && ship_state.throttle < -0.05 {
                -1.0
            } else {
                1.0
            };
            let yaw_torque = ship_up
                * (-ship_state.rudder * reverse_sign * flow_effectiveness * mass * 5.6 * sub_fraction);
            rb.add_torque(to_rvec(yaw_torque), true);

            // Downward stern tension when deep abyssal winch carries heavy cable/specimen load
            if ship_state.winch_depth > 5.0 {
                let cable_pull = Vec3::NEG_Y * (ship_state.winch_depth * mass * 0.0032);
                rb.add_force_at_point(to_rvec(cable_pull), to_rvec(pos - ship_fwd * 6.8), true);
            }
        }

        if bow_slam_accum > 0.22 {
            shock_q.shocks.push(PhysicalShock {
                world_impulse: (ship_up * 0.75 - ship_fwd * 0.45) * bow_slam_accum.min(2.2),
                severity: bow_slam_accum.clamp(0.25, 1.4),
                is_hull_scrape: false,
            });
        }
    }

    // Step deterministic Rapier3D SIMD simulation
    sim.world.step();

    // Sync Rapier RigidBody back to Bevy Transform & ShipState, and detect sudden collision jolts
    let rb = &sim.world.bodies[ship_handle];
    let new_pos = from_rvec(rb.translation());
    let new_rot = from_rrot(rb.rotation());
    let new_vel = from_rvec(rb.linvel());
    let new_angvel = from_rvec(rb.angvel());

    let accel = (new_vel - prev_vel) / dt.max(1e-4);
    ship_state.deck_acceleration = accel;
    ship_state.linear_velocity = new_vel;
    ship_state.angular_velocity = new_angvel;

    // Hull creak intensity driven by wave roll/pitch angular stress
    shock_q.latest_hull_creak = (new_angvel.length() * 1.45 + accel.length() * 0.08).clamp(0.0, 1.5);

    // Sudden collision impact (grounding on island shoal / bumping pier / Leviathan ram)
    let horiz_dv = Vec2::new(new_vel.x - prev_vel.x, new_vel.z - prev_vel.z).length();
    if horiz_dv > 1.35 {
        let impact_sev = (horiz_dv * 0.42).clamp(0.35, 1.85);
        ship_state.hull_integrity = (ship_state.hull_integrity - impact_sev * 2.8).max(12.0);
        shock_q.shocks.push(PhysicalShock {
            world_impulse: -(new_vel - prev_vel) * 0.65 + Vec3::Y * 0.4,
            severity: impact_sev,
            is_hull_scrape: true,
        });
    }

    ship_tf.translation = new_pos;
    ship_tf.rotation = new_rot;
}

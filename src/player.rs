use bevy::{
    camera::visibility::Visibility,
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    post_process::bloom::Bloom,
    prelude::*,
};

use crate::{
    animation::{SailorAnimMode, SailorRig},
    procedural_meshes::ProceduralPalette,
    ship::{ExploitationLedger, SHIP_DECK_Y, ShipState},
    wave_field::{
        ISLAND_CENTER, PIER_DECK_HEIGHT, PIER_END, PIER_START, distance_to_segment,
        pier_walkway_height, seabed_height,
    },
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CameraViewMode {
    ThirdPerson,
    FirstPerson,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SailorSurface {
    OnShipDeck,
    OnIslandLand,
}

#[derive(Component)]
pub struct SailorController {
    pub surface: SailorSurface,
    pub steering_helm: bool,
    /// Position in ship-local space when `OnShipDeck`
    pub deck_local_pos: Vec3,
    pub deck_local_yaw: f32,
    /// Position in world space when `OnIslandLand`
    pub land_world_pos: Vec3,
    pub land_yaw: f32,
}

#[derive(Component)]
pub struct MarineCameraRig {
    pub mode: CameraViewMode,
    pub orbit_yaw: f32,
    pub orbit_pitch: f32,
    pub orbit_distance: f32,
    pub smoothed_focus: Vec3,
}

pub struct PlayerCameraPlugin;

impl Plugin for PlayerCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                handle_sailor_and_helm_controls,
                update_marine_camera_transform,
            )
                .chain()
                .run_if(crate::loading::is_game_ready),
        );
    }
}

pub(crate) fn spawn_sailor_and_camera(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    palette: Res<ProceduralPalette>,
) {
    let pelvis_mesh = meshes.add(Cuboid::new(0.34, 0.18, 0.22));
    let torso_mesh = meshes.add(Cuboid::new(0.42, 0.52, 0.25));
    let head_mesh = meshes.add(Sphere::new(0.135));
    let hat_brim_mesh = meshes.add(Cylinder::new(0.23, 0.03));
    let upper_arm_mesh = meshes.add(Capsule3d::new(0.068, 0.22));
    let lower_arm_mesh = meshes.add(Capsule3d::new(0.058, 0.21));
    let upper_leg_mesh = meshes.add(Capsule3d::new(0.085, 0.34));
    let lower_leg_mesh = meshes.add(Capsule3d::new(0.075, 0.34));

    let sailor_root = commands
        .spawn((
            Name::new("PlayerSailor"),
            Transform::from_translation(crate::ship::HELM_STAND_LOCAL_POS + Vec3::Y * 0.25),
            Visibility::Inherited,
            SailorController {
                surface: SailorSurface::OnShipDeck,
                steering_helm: true,
                deck_local_pos: crate::ship::HELM_STAND_LOCAL_POS,
                deck_local_yaw: 0.0,
                land_world_pos: Vec3::new(PIER_END.x, PIER_DECK_HEIGHT, PIER_END.y),
                land_yaw: 0.0,
            },
        ))
        .id();

    let mut pelvis_e = Entity::PLACEHOLDER;
    let mut torso_e = Entity::PLACEHOLDER;
    let mut head_e = Entity::PLACEHOLDER;
    let mut alu_e = Entity::PLACEHOLDER;
    let mut all_e = Entity::PLACEHOLDER;
    let mut aru_e = Entity::PLACEHOLDER;
    let mut arl_e = Entity::PLACEHOLDER;
    let mut llu_e = Entity::PLACEHOLDER;
    let mut lll_e = Entity::PLACEHOLDER;
    let mut lru_e = Entity::PLACEHOLDER;
    let mut lrl_e = Entity::PLACEHOLDER;

    commands.entity(sailor_root).with_children(|p| {
        pelvis_e = p
            .spawn((
                Mesh3d(pelvis_mesh),
                MeshMaterial3d(palette.sailor_trousers.clone()),
                Transform::from_xyz(0.0, 0.88, 0.0),
            ))
            .id();

        torso_e = p
            .spawn((
                Mesh3d(torso_mesh),
                MeshMaterial3d(palette.sailor_oilskin.clone()),
                Transform::from_xyz(0.0, 1.15, 0.0),
            ))
            .id();

        head_e = p
            .spawn((
                Mesh3d(head_mesh),
                MeshMaterial3d(palette.sailor_skin.clone()),
                Transform::from_xyz(0.0, 1.48, 0.0),
            ))
            .with_children(|h| {
                // Classic yellow maritime Sou'wester rain hat!
                h.spawn((
                    Mesh3d(hat_brim_mesh),
                    MeshMaterial3d(palette.sailor_oilskin.clone()),
                    Transform::from_xyz(0.0, 0.09, 0.03)
                        .with_rotation(Quat::from_rotation_x(-0.18)),
                ));
            })
            .id();

        alu_e = p
            .spawn((
                Mesh3d(upper_arm_mesh.clone()),
                MeshMaterial3d(palette.sailor_oilskin.clone()),
                Transform::IDENTITY,
            ))
            .id();
        all_e = p
            .spawn((
                Mesh3d(lower_arm_mesh.clone()),
                MeshMaterial3d(palette.sailor_oilskin.clone()),
                Transform::IDENTITY,
            ))
            .id();
        aru_e = p
            .spawn((
                Mesh3d(upper_arm_mesh),
                MeshMaterial3d(palette.sailor_oilskin.clone()),
                Transform::IDENTITY,
            ))
            .id();
        arl_e = p
            .spawn((
                Mesh3d(lower_arm_mesh),
                MeshMaterial3d(palette.sailor_oilskin.clone()),
                Transform::IDENTITY,
            ))
            .id();

        llu_e = p
            .spawn((
                Mesh3d(upper_leg_mesh.clone()),
                MeshMaterial3d(palette.sailor_trousers.clone()),
                Transform::IDENTITY,
            ))
            .id();
        lll_e = p
            .spawn((
                Mesh3d(lower_leg_mesh.clone()),
                MeshMaterial3d(palette.sailor_trousers.clone()),
                Transform::IDENTITY,
            ))
            .id();
        lru_e = p
            .spawn((
                Mesh3d(upper_leg_mesh),
                MeshMaterial3d(palette.sailor_trousers.clone()),
                Transform::IDENTITY,
            ))
            .id();
        lrl_e = p
            .spawn((
                Mesh3d(lower_leg_mesh),
                MeshMaterial3d(palette.sailor_trousers.clone()),
                Transform::IDENTITY,
            ))
            .id();
    });

    commands.entity(sailor_root).insert(SailorRig {
        mode: SailorAnimMode::SteeringHelm,
        gait_phase: 0.0,
        move_local_vel: Vec3::ZERO,
        spine_angles: Vec3::ZERO,
        spine_ang_vel: Vec3::ZERO,
        head_angles: Vec3::ZERO,
        head_ang_vel: Vec3::ZERO,
        left_arm_angles: Vec3::new(-0.9, 0.15, 0.2),
        left_arm_vel: Vec3::ZERO,
        right_arm_angles: Vec3::new(-0.9, -0.15, -0.2),
        right_arm_vel: Vec3::ZERO,
        muscle_relax: 0.0,
        balance_reflex_timer: 0.0,
        balance_reflex_dir: Vec3::ZERO,
        spine_inertial: default(),
        left_arm_inertial: default(),
        right_arm_inertial: default(),
        left_leg_inertial: default(),
        right_leg_inertial: default(),
        pelvis_entity: pelvis_e,
        torso_entity: torso_e,
        head_entity: head_e,
        arm_l_upper: alu_e,
        arm_l_lower: all_e,
        arm_r_upper: aru_e,
        arm_r_lower: arl_e,
        leg_l_upper: llu_e,
        leg_l_lower: lll_e,
        leg_r_upper: lru_e,
        leg_r_lower: lrl_e,
    });

    // Main HDR Marine Camera with ACES Filmic Tonemapping, Bloom, DistanceFog, and 3D Spatial Audio Listener
    commands.spawn((
        Name::new("MarineMainCamera"),
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            far: 1600.0,
            ..default()
        }),
        Tonemapping::AcesFitted,
        Bloom {
            intensity: 0.18,
            ..default()
        },
        DistanceFog {
            color: Color::srgb(0.18, 0.24, 0.31),
            directional_light_color: Color::srgba(1.0, 0.72, 0.42, 0.35),
            directional_light_exponent: 22.0,
            falloff: FogFalloff::ExponentialSquared { density: 0.0028 },
        },
        SpatialListener::new(0.28),
        Transform::from_xyz(0.0, 5.8, 13.5).looking_at(Vec3::new(0.0, 1.9, -2.0), Vec3::Y),
        MarineCameraRig {
            mode: CameraViewMode::ThirdPerson,
            orbit_yaw: 0.16,
            orbit_pitch: 0.25,
            orbit_distance: 13.5,
            smoothed_focus: Vec3::new(0.0, 1.9, 0.0),
        },
    ));
}

fn handle_sailor_and_helm_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut ledger: ResMut<ExploitationLedger>,
    mut ship_q: Query<(&Transform, &mut ShipState), Without<SailorController>>,
    mut sailor_q: Query<(&mut Transform, &mut SailorController, &mut SailorRig)>,
) {
    let dt = time.delta_secs();
    let Some((ship_tf, mut ship)) = ship_q.iter_mut().next() else {
        return;
    };
    let Some((mut sailor_tf, mut ctrl, mut rig)) = sailor_q.iter_mut().next() else {
        return;
    };

    // Toggle Helm <-> Free Deck/Land Walk (`E`)
    if keys.just_pressed(KeyCode::KeyE) && ctrl.surface == SailorSurface::OnShipDeck {
        if ctrl.steering_helm {
            ctrl.steering_helm = false;
            rig.set_mode(SailorAnimMode::IdleBrace);
            ledger.push_msg("Barre relâchée : déplacez-vous librement sur le pont (ou débarquez au ponton [B])");
        } else {
            ctrl.steering_helm = true;
            ctrl.deck_local_pos = crate::ship::HELM_STAND_LOCAL_POS;
            ctrl.deck_local_yaw = 0.0;
            rig.move_local_vel = Vec3::ZERO;
            rig.set_mode(SailorAnimMode::SteeringHelm);
            ledger.push_msg("Timonerie engagée : [Z/S] Moteur | [Q/D] Barre | [V] Vue Passerelle 1P/3P");
        }
    }

    // Board / Disembark onto Wooden Mooring Pier & Rocky Outpost Island (`B`)
    if keys.just_pressed(KeyCode::KeyB) {
        match ctrl.surface {
            SailorSurface::OnShipDeck => {
                let ship_xz = Vec2::new(ship_tf.translation.x, ship_tf.translation.z);
                let dist_to_pier = distance_to_segment(ship_xz, PIER_START, PIER_END);
                let dist_to_island = ship_xz.distance(ISLAND_CENTER);
                if dist_to_pier < 16.0 || dist_to_island < 62.0 {
                    ctrl.steering_helm = false;
                    ctrl.surface = SailorSurface::OnIslandLand;
                    // Place sailor safely on pier head or nearest dry shoreline
                    let target_xz = if dist_to_pier < 18.0 {
                        PIER_END
                    } else {
                        let dir = (ship_xz - ISLAND_CENTER).normalize_or_zero();
                        ISLAND_CENTER + dir * 34.0
                    };
                    let ground_y = pier_walkway_height(target_xz.x, target_xz.y)
                        .unwrap_or_else(|| seabed_height(target_xz.x, target_xz.y).max(0.35));
                    ctrl.land_world_pos = Vec3::new(target_xz.x, ground_y, target_xz.y);
                    rig.set_mode(SailorAnimMode::IdleBrace);
                    ledger.push_msg("Débarqué sur l'Île du Phare ! Explorez à pied ou revenez à bord avec [B]");
                } else {
                    ledger.push_msg("Trop loin de la côte : approchez-vous du ponton illuminé de l'Île du Phare pour débarquer !");
                }
            }
            SailorSurface::OnIslandLand => {
                let sailor_xz = Vec2::new(ctrl.land_world_pos.x, ctrl.land_world_pos.z);
                let ship_xz = Vec2::new(ship_tf.translation.x, ship_tf.translation.z);
                if sailor_xz.distance(ship_xz) < 22.0 {
                    ctrl.surface = SailorSurface::OnShipDeck;
                    ctrl.deck_local_pos = Vec3::new(0.0, SHIP_DECK_Y, 0.8);
                    rig.set_mode(SailorAnimMode::IdleBrace);
                    ledger.push_msg("De retour sur le pont du Nautilus IV ! Appuyez sur [E] pour reprendre la barre");
                } else {
                    ledger.push_msg("Rapprochez-vous du bateau sur le ponton pour remonter à bord [B]");
                }
            }
        }
    }

    // Physical scancodes KeyW/KeyS/KeyA/KeyD map automatically to Z/S/Q/D on French AZERTY and W/S/A/D on QWERTY!
    let fwd_input = (keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as i32 as f32
        - (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as i32 as f32;
    let right_input = (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i32 as f32
        - (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i32 as f32;

    if ctrl.surface == SailorSurface::OnShipDeck && ctrl.steering_helm {
        // Ship Navigation Controls
        if fwd_input.abs() > 0.01 {
            ship.throttle = (ship.throttle + fwd_input * dt * 0.52).clamp(-0.60, 1.0);
        }
        if keys.just_pressed(KeyCode::Space) {
            ship.throttle = 0.0;
            ship.rudder = 0.0;
            ledger.push_msg("Machines STOP — barre à zéro");
        }

        if right_input.abs() > 0.01 {
            ship.rudder = (ship.rudder + right_input * dt * 1.35).clamp(-1.0, 1.0);
        } else {
            // Smooth self-centering hydraulic rudder assist
            let return_step = dt * 0.55;
            if ship.rudder.abs() <= return_step {
                ship.rudder = 0.0;
            } else {
                ship.rudder -= ship.rudder.signum() * return_step;
            }
        }

        rig.move_local_vel = Vec3::ZERO;
        rig.set_mode(SailorAnimMode::SteeringHelm);
        ctrl.deck_local_pos = Vec3::new(0.0, SHIP_DECK_Y, -0.38);
        ctrl.deck_local_yaw = 0.0;

        sailor_tf.translation = ship_tf.translation + ship_tf.rotation * ctrl.deck_local_pos;
        sailor_tf.rotation = ship_tf.rotation;
    } else if ctrl.surface == SailorSurface::OnShipDeck {
        // Free Walking / Sprinting across the pitching Ship Deck!
        let sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let max_spd = if sprinting { 4.8 } else { 2.65 };

        if right_input.abs() > 0.01 {
            ctrl.deck_local_yaw -= right_input * dt * 2.5;
        }
        let local_rot = Quat::from_rotation_y(ctrl.deck_local_yaw);
        let local_dir = local_rot * Vec3::new(0.0, 0.0, -fwd_input);
        let vel = local_dir * max_spd;

        ctrl.deck_local_pos += vel * dt;
        // Keep inside gunwales & around cabin
        ctrl.deck_local_pos.x = ctrl.deck_local_pos.x.clamp(-1.95, 1.95);
        ctrl.deck_local_pos.z = ctrl.deck_local_pos.z.clamp(-6.4, 6.2);
        // Simple wheelhouse cabin obstacle box (`x in -1.65..1.65, z in -4.8..-1.55`)
        if ctrl.deck_local_pos.z < -1.45 && ctrl.deck_local_pos.z > -4.85 && ctrl.deck_local_pos.x.abs() < 1.65 {
            if ctrl.deck_local_pos.x >= 0.0 {
                ctrl.deck_local_pos.x = 1.66;
            } else {
                ctrl.deck_local_pos.x = -1.66;
            }
        }
        ctrl.deck_local_pos.y = SHIP_DECK_Y;

        rig.move_local_vel = Vec3::new(0.0, 0.0, -fwd_input * max_spd);
        if fwd_input.abs() > 0.05 {
            rig.set_mode(if sprinting {
                SailorAnimMode::Sprint
            } else {
                SailorAnimMode::Walk
            });
        } else if (ship.winch_target_depth - ship.winch_depth).abs() > 0.2
            && ctrl.deck_local_pos.z > 3.2
        {
            rig.set_mode(SailorAnimMode::OperatingWinch);
        } else {
            rig.set_mode(SailorAnimMode::IdleBrace);
        }

        sailor_tf.translation = ship_tf.translation + ship_tf.rotation * ctrl.deck_local_pos;
        sailor_tf.rotation = ship_tf.rotation * local_rot;
    } else {
        // Walking & Exploring on the Wooden Pier & Rocky Lighthouse Island!
        let sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
        let max_spd = if sprinting { 5.8 } else { 3.4 };

        if right_input.abs() > 0.01 {
            ctrl.land_yaw -= right_input * dt * 2.6;
        }
        let rot = Quat::from_rotation_y(ctrl.land_yaw);
        let move_vec = rot * Vec3::new(0.0, 0.0, -fwd_input) * (max_spd * dt);
        let candidate = ctrl.land_world_pos + move_vec;

        // Check walkable surface: either on wooden pier OR on island terrain above shallow surf (`y > -0.35m`)
        let pier_h = pier_walkway_height(candidate.x, candidate.z);
        let terrain_h = seabed_height(candidate.x, candidate.z);
        let next_y = if let Some(py) = pier_h {
            Some(py.max(terrain_h))
        } else if terrain_h > -0.30 {
            Some(terrain_h)
        } else {
            None
        };

        if let Some(valid_y) = next_y {
            ctrl.land_world_pos.x = candidate.x;
            ctrl.land_world_pos.z = candidate.z;
            ctrl.land_world_pos.y = ctrl.land_world_pos.y.lerp(valid_y, (dt * 14.0).min(1.0));
        }

        rig.move_local_vel = Vec3::new(0.0, 0.0, -fwd_input * max_spd);
        if fwd_input.abs() > 0.05 {
            rig.set_mode(if sprinting {
                SailorAnimMode::Sprint
            } else {
                SailorAnimMode::Walk
            });
        } else {
            rig.set_mode(SailorAnimMode::IdleBrace);
        }

        sailor_tf.translation = ctrl.land_world_pos;
        sailor_tf.rotation = rot;
    }
}

fn update_marine_camera_transform(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_btns: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    sailor_q: Query<(&Transform, &SailorController, &SailorRig), Without<MarineCameraRig>>,
    ship_q: Query<&Transform, (With<ShipState>, Without<MarineCameraRig>, Without<SailorController>)>,
    mut head_vis_q: Query<&mut Visibility, Without<MarineCameraRig>>,
    mut cam_q: Query<(&mut Transform, &mut MarineCameraRig)>,
) {
    let dt = time.delta_secs();
    let Some((sailor_tf, ctrl, rig)) = sailor_q.iter().next() else {
        return;
    };
    let Some((mut cam_tf, mut cam_rig)) = cam_q.iter_mut().next() else {
        return;
    };

    // Toggle 1st-Person <-> 3rd-Person (`V`, `C`, or `F10`)
    if keys.just_pressed(KeyCode::KeyV)
        || keys.just_pressed(KeyCode::KeyC)
        || keys.just_pressed(KeyCode::F10)
    {
        cam_rig.mode = match cam_rig.mode {
            CameraViewMode::ThirdPerson => CameraViewMode::FirstPerson,
            CameraViewMode::FirstPerson => CameraViewMode::ThirdPerson,
        };
    }

    // Hide sailor's head/hat mesh in 1st-person so view is unobstructed while keeping arms/deck visible!
    if let Ok(mut vis) = head_vis_q.get_mut(rig.head_entity) {
        *vis = match cam_rig.mode {
            CameraViewMode::FirstPerson => Visibility::Hidden,
            CameraViewMode::ThirdPerson => Visibility::Inherited,
        };
    }

    // Mouse look when holding Left or Right mouse button (works seamlessly on both Native & WebGL2!)
    if mouse_btns.pressed(MouseButton::Right) || mouse_btns.pressed(MouseButton::Left) {
        cam_rig.orbit_yaw -= mouse_motion.delta.x * 0.0042;
        cam_rig.orbit_pitch = (cam_rig.orbit_pitch - mouse_motion.delta.y * 0.0036).clamp(-0.45, 1.18);
    }

    // Mouse wheel zoom in 3rd-person
    if mouse_scroll.delta.y.abs() > 0.001 && cam_rig.mode == CameraViewMode::ThirdPerson {
        cam_rig.orbit_distance = (cam_rig.orbit_distance - mouse_scroll.delta.y * 1.15).clamp(3.2, 28.0);
    }

    match cam_rig.mode {
        CameraViewMode::FirstPerson => {
            // Eye position at sailor's head including Active Ragdoll physical sway!
            let spine_rot = Quat::from_euler(
                EulerRot::YXZ,
                rig.spine_angles.y,
                rig.spine_angles.x,
                rig.spine_angles.z,
            );
            let local_eye = Vec3::new(0.0, 0.88, 0.0)
                + spine_rot * Vec3::new(0.0, 0.64, -0.08);
            let eye_world = sailor_tf.translation + sailor_tf.rotation * local_eye;

            // Blend 35% of ship/body roll with 65% horizon stabilization so storms feel real without motion sickness
            let base_fwd = sailor_tf.forward().as_vec3();
            let base_yaw = base_fwd.x.atan2(base_fwd.z) + std::f32::consts::PI;
            let look_yaw = base_yaw + cam_rig.orbit_yaw;
            let look_pitch = (-cam_rig.orbit_pitch * 0.75 - rig.spine_angles.x * 0.35).clamp(-1.1, 1.1);
            let body_roll = -rig.spine_angles.z * 0.35;

            cam_tf.translation = eye_world;
            cam_tf.rotation = Quat::from_euler(EulerRot::YXZ, look_yaw, look_pitch, body_roll);
        }
        CameraViewMode::ThirdPerson => {
            let focus_raw = if ctrl.steering_helm && ctrl.surface == SailorSurface::OnShipDeck {
                // Frame both the Sailor at the wheel AND the full pitching Trawler bow!
                ship_q
                    .iter()
                    .next()
                    .map(|stf| stf.translation + Vec3::new(0.0, 2.2, 0.0))
                    .unwrap_or(sailor_tf.translation + Vec3::Y * 1.5)
            } else {
                sailor_tf.translation + Vec3::Y * 1.45
            };

            cam_rig.smoothed_focus = cam_rig
                .smoothed_focus
                .lerp(focus_raw, (dt * 12.0).clamp(0.0, 1.0));

            let fwd = sailor_tf.forward().as_vec3();
            let heading_yaw = (-fwd.x).atan2(-fwd.z);
            let total_yaw = heading_yaw + cam_rig.orbit_yaw;
            let pitch = cam_rig.orbit_pitch.max(0.06);

            let offset = Vec3::new(
                total_yaw.sin() * pitch.cos(),
                pitch.sin(),
                total_yaw.cos() * pitch.cos(),
            ) * cam_rig.orbit_distance;

            let mut desired_pos = cam_rig.smoothed_focus + offset;
            // Prevent camera from clipping underwater or into rocky island cliffs
            let min_ground = seabed_height(desired_pos.x, desired_pos.z).max(0.0) + 1.35;
            if desired_pos.y < min_ground {
                desired_pos.y = min_ground;
            }

            *cam_tf = Transform::from_translation(desired_pos)
                .looking_at(cam_rig.smoothed_focus, Vec3::Y);
        }
    }
}

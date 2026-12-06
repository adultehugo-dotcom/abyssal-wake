use bevy::prelude::*;

use crate::physics::PhysicalShockQueue;

/// Closed-form critically damped spring inertializer preserving C1 continuity
/// (both angular position AND angular velocity) across arbitrary instant state transitions.
#[derive(Clone, Copy, Debug, Default)]
pub struct InertialChannel {
    pub offset: Vec3,
    pub vel: Vec3,
    pub prev_output: Vec3,
    pub current_vel: Vec3,
}

impl InertialChannel {
    /// Triggered at the exact frame an animation state changes: captures residual offset & velocity
    /// relative to the new target pose so ZERO pop and ZERO wait occur.
    pub fn notify_transition(&mut self, new_target: Vec3) {
        self.offset = self.prev_output - new_target;
        self.vel = self.current_vel;
    }

    /// Evaluates inertialized value at timestep `dt` with half-life stiffness `omega`.
    pub fn evaluate(&mut self, target: Vec3, omega: f32, dt: f32) -> Vec3 {
        let e = (-omega * dt).exp();
        let j1 = self.vel + self.offset * omega;
        self.offset = (self.offset + j1 * dt) * e;
        self.vel = (self.vel - j1 * (omega * dt)) * e;

        let out = target + self.offset;
        if dt > 1e-5 {
            self.current_vel = (out - self.prev_output) / dt;
        }
        self.prev_output = out;
        out
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SailorAnimMode {
    #[default]
    IdleBrace,
    Walk,
    Sprint,
    SteeringHelm,
    OperatingWinch,
}

/// Full Hybrid Rig + Inertialization + Active Ragdoll PD Controller for the Sailor.
#[derive(Component)]
pub struct SailorRig {
    pub mode: SailorAnimMode,
    pub gait_phase: f32,
    pub move_local_vel: Vec3,

    // Active Ragdoll PD dynamical state (angles in rad, angular velocities in rad/s)
    pub spine_angles: Vec3,
    pub spine_ang_vel: Vec3,
    pub head_angles: Vec3,
    pub head_ang_vel: Vec3,
    pub left_arm_angles: Vec3,
    pub left_arm_vel: Vec3,
    pub right_arm_angles: Vec3,
    pub right_arm_vel: Vec3,

    /// Muscle relaxation after a violent hit (`0.0` = full muscle tone, `0.85` = stunned/ragdoll reflex)
    pub muscle_relax: f32,
    /// Reflexive arm raise impulse vector triggered when thrown off-balance
    pub balance_reflex_timer: f32,
    pub balance_reflex_dir: Vec3,

    // Inertialization channels per limb group
    pub spine_inertial: InertialChannel,
    pub left_arm_inertial: InertialChannel,
    pub right_arm_inertial: InertialChannel,
    pub left_leg_inertial: InertialChannel,
    pub right_leg_inertial: InertialChannel,

    // Spawned visual bone entities
    pub pelvis_entity: Entity,
    pub torso_entity: Entity,
    pub head_entity: Entity,
    pub arm_l_upper: Entity,
    pub arm_l_lower: Entity,
    pub arm_r_upper: Entity,
    pub arm_r_lower: Entity,
    pub leg_l_upper: Entity,
    pub leg_l_lower: Entity,
    pub leg_r_upper: Entity,
    pub leg_r_lower: Entity,
}

impl SailorRig {
    /// Changes locomotion/interaction state with instantaneous C1 Inertialization (never cuts or waits!).
    pub fn set_mode(&mut self, next: SailorAnimMode) {
        if self.mode != next {
            self.mode = next;
            let (sp_t, la_t, ra_t) = self.target_upper_poses(0.0, 0.0);
            self.spine_inertial.notify_transition(sp_t);
            self.left_arm_inertial.notify_transition(la_t);
            self.right_arm_inertial.notify_transition(ra_t);
        }
    }

    /// Injects an external 3D physical force/shock in the sailor's local coordinate frame,
    /// combining it with the sailor's existing movement momentum!
    pub fn apply_physical_impulse(&mut self, local_impulse: Vec3, severity: f32) {
        // Combine external hit vector with the character's ongoing body velocity!
        let combined = local_impulse + self.move_local_vel * 0.42;

        // Pitch (X) and Roll (Z) torque on the spine from horizontal force
        self.spine_ang_vel.x += combined.z * 3.4;
        self.spine_ang_vel.z -= combined.x * 3.4;
        self.spine_ang_vel.y += (combined.x * combined.z).clamp(-1.5, 1.5) * 1.8;

        // Whipplash inertia on neck/head
        self.head_ang_vel.x += combined.z * 4.6;
        self.head_ang_vel.z -= combined.x * 4.2;

        // Reflexive arm counter-balance: arms fling UPWARD and opposite to fall direction,
        // carrying the momentum of the blow!
        let arm_up_burst = (severity * 6.8).clamp(2.2, 11.5);
        self.left_arm_vel.x -= arm_up_burst + combined.z.abs() * 2.1;
        self.left_arm_vel.z += (0.8 + severity * 1.4) + (-combined.x).max(0.0) * 2.5;

        self.right_arm_vel.x -= arm_up_burst + combined.z.abs() * 2.1;
        self.right_arm_vel.z -= (0.8 + severity * 1.4) + (combined.x).max(0.0) * 2.5;

        self.muscle_relax = (self.muscle_relax + severity * 0.68).clamp(0.0, 0.88);
        self.balance_reflex_timer = (0.42 + severity * 0.35).min(0.95);
        self.balance_reflex_dir = combined.normalize_or_zero();
    }

    pub fn target_upper_poses(&self, helm_wheel_angle: f32, winch_active: f32) -> (Vec3, Vec3, Vec3) {
        let p = self.gait_phase;
        let speed = Vec2::new(self.move_local_vel.x, self.move_local_vel.z).length();
        let stride_amp = (speed / 4.2).clamp(0.0, 1.25);

        let (mut spine, mut l_arm, mut r_arm) = match self.mode {
            SailorAnimMode::IdleBrace => {
                let breath = (p * 1.6).sin() * 0.035;
                (
                    Vec3::new(0.04 + breath, 0.0, 0.0),
                    Vec3::new(0.10, 0.0, 0.14),
                    Vec3::new(0.10, 0.0, -0.14),
                )
            }
            SailorAnimMode::Walk => (
                Vec3::new(
                    0.09 * stride_amp,
                    (p).sin() * 0.09 * stride_amp,
                    (p).cos() * 0.04 * stride_amp,
                ),
                Vec3::new(-(p).sin() * 0.55 * stride_amp, 0.0, 0.12),
                Vec3::new((p).sin() * 0.55 * stride_amp, 0.0, -0.12),
            ),
            SailorAnimMode::Sprint => (
                Vec3::new(0.24, (p).sin() * 0.16, (p).cos() * 0.07),
                Vec3::new(-(p).sin() * 0.95 - 0.18, 0.0, 0.18),
                Vec3::new((p).sin() * 0.95 - 0.18, 0.0, -0.18),
            ),
            SailorAnimMode::SteeringHelm => {
                // Hands reach forward to grip the ship's wheel spokes and turn with rudder!
                let turn = helm_wheel_angle * 0.55;
                (
                    Vec3::new(0.11, -turn * 0.12, -turn * 0.08),
                    Vec3::new(-0.98 + turn * 0.38, 0.18, 0.22),
                    Vec3::new(-0.98 - turn * 0.38, -0.18, -0.22),
                )
            }
            SailorAnimMode::OperatingWinch => (
                Vec3::new(0.22, 0.08, 0.0),
                Vec3::new(-0.85 + winch_active * 0.25, 0.1, 0.15),
                Vec3::new(-1.05 - winch_active * 0.35, -0.1, -0.15),
            ),
        };

        // Active balance-recovery pose overlay during sudden physical impacts / rogue waves
        if self.balance_reflex_timer > 0.01 {
            let w = (self.balance_reflex_timer / 0.55).clamp(0.0, 1.0);
            spine.x += self.balance_reflex_dir.z * 0.28 * w;
            spine.z -= self.balance_reflex_dir.x * 0.28 * w;
            // Arms instinctively raise high & wide to regain balance
            l_arm.x -= 1.35 * w;
            l_arm.z += 0.72 * w;
            r_arm.x -= 1.35 * w;
            r_arm.z -= 0.72 * w;
        }

        (spine, l_arm, r_arm)
    }
}

/// Analytical 3D Two-Bone Inverse Kinematics solver.
/// Given hip/shoulder `root`, target `goal` (foot/hand), bone lengths `l1`, `l2`, and `pole_dir` (knee/elbow bend hint),
/// returns `(joint_mid_pos, clamped_goal_pos)`.
pub fn solve_two_bone_ik(
    root: Vec3,
    goal: Vec3,
    l1: f32,
    l2: f32,
    pole_dir: Vec3,
) -> (Vec3, Vec3) {
    let to_goal = goal - root;
    let raw_dist = to_goal.length().max(1e-4);
    let max_reach = (l1 + l2) * 0.992;
    let min_reach = (l1 - l2).abs() + 0.04;
    let dist = raw_dist.clamp(min_reach, max_reach);
    let dir = to_goal / raw_dist;
    let eff_goal = root + dir * dist;

    // Law of cosines for upper bone angle alpha
    let cos_alpha = ((l1 * l1 + dist * dist - l2 * l2) / (2.0 * l1 * dist)).clamp(-1.0, 1.0);
    let sin_alpha = (1.0 - cos_alpha * cos_alpha).max(0.0).sqrt();

    // Orthogonal bend axis in plane of (dir, pole_dir)
    let side = dir.cross(pole_dir).normalize_or_zero();
    let bend_dir = if side.length_squared() < 1e-4 {
        dir.any_orthonormal_vector()
    } else {
        side.cross(dir).normalize()
    };

    let mid_joint = root + dir * (l1 * cos_alpha) + bend_dir * (l1 * sin_alpha);
    (mid_joint, eff_goal)
}

/// Multi-segment dynamic biomechanical spine chain (used for the 28-segment Loch Ness / Leviathan).
#[derive(Component)]
pub struct SegmentedSpine {
    pub positions: Vec<Vec3>,
    pub velocities: Vec<Vec3>,
    pub radii: Vec<f32>,
    pub segment_entities: Vec<Entity>,
    pub head_entity: Entity,
    pub spacing: f32,
    pub wave_phase: f32,
}

pub struct HybridAnimationPlugin;

impl Plugin for HybridAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            step_sailor_active_ragdoll_and_ik
                .after(crate::physics::PhysicsWorldPlugin::step_label())
                .run_if(crate::loading::is_game_ready),
        );
    }
}

impl crate::physics::PhysicsWorldPlugin {
    pub fn step_label() -> impl SystemSet {
        PhysicsStepSet
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PhysicsStepSet;

/// Advances the Sailor's Inertialization + PD Active Ragdoll muscles + Two-Bone Leg IK at 60 Hz!
fn step_sailor_active_ragdoll_and_ik(
    time: Res<Time<Fixed>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut shock_q: ResMut<PhysicalShockQueue>,
    ship_q: Query<(&Transform, &crate::ship::ShipState), Without<SailorRig>>,
    mut sailor_q: Query<(&Transform, &mut SailorRig)>,
    mut bone_transforms: Query<&mut Transform, (Without<SailorRig>, Without<crate::ship::ShipState>)>,
) {
    let dt = time.delta_secs();
    let Some((sailor_tf, mut rig)) = sailor_q.iter_mut().next() else {
        shock_q.shocks.clear();
        return;
    };

    let sailor_rot_inv = sailor_tf.rotation.inverse();

    // Consume all real physics shocks (wave slams, shoal groundings, Leviathan strikes)
    for shock in shock_q.shocks.drain(..) {
        let mut local_imp = sailor_rot_inv * shock.world_impulse;
        if shock.is_hull_scrape {
            local_imp.y += 0.45 * shock.severity;
        }
        rig.apply_physical_impulse(local_imp, shock.severity);
    }

    // Manual physical blow test (`K`): lets the player test taking a sudden directional force
    // at ANY point mid-walk/sprint/steer to observe momentum-conserving arm-raise & torso reaction!
    if keys.just_pressed(KeyCode::KeyK) {
        let phase_angle = rig.gait_phase * 1.7 + 0.6;
        let test_hit = Vec3::new(phase_angle.cos() * 2.4, 0.5, phase_angle.sin() * 2.4);
        rig.apply_physical_impulse(test_hit, 1.15);
    }

    // Continuous ship deck inertia: waves accelerating the ship push the sailor's upper body!
    let mut helm_angle = 0.0_f32;
    let mut winch_wave = 0.0_f32;
    let mut deck_roll_slope = Vec2::ZERO;
    if let Some((ship_tf, ship_st)) = ship_q.iter().next() {
        helm_angle = ship_st.rudder * 1.6;
        winch_wave = (ship_st.winch_depth * 0.9).sin();
        let local_deck_acc = sailor_rot_inv * (-ship_st.deck_acceleration * 0.11);
        rig.spine_ang_vel.x += local_deck_acc.z.clamp(-2.5, 2.5) * dt * 6.5;
        rig.spine_ang_vel.z -= local_deck_acc.x.clamp(-2.5, 2.5) * dt * 6.5;

        // Measure ship deck roll & pitch relative to gravity for realistic Two-Bone Knee Bracing IK!
        let local_up = sailor_rot_inv * Vec3::Y;
        deck_roll_slope = Vec2::new(local_up.x, local_up.z);
        let _ = ship_tf;
    }

    // Advance gait phase smoothly proportional to real locomotion speed
    let horiz_spd = Vec2::new(rig.move_local_vel.x, rig.move_local_vel.z).length();
    rig.gait_phase += dt * (1.8 + horiz_spd * 2.35);

    rig.muscle_relax = (rig.muscle_relax - dt * 1.55).max(0.0);
    rig.balance_reflex_timer = (rig.balance_reflex_timer - dt).max(0.0);

    // 1. Compute raw target poses & pass through C1 Inertializers
    let (raw_spine, raw_la, raw_ra) = rig.target_upper_poses(helm_angle, winch_wave);
    let inert_spine = rig.spine_inertial.evaluate(raw_spine, 14.0, dt);
    let inert_la = rig.left_arm_inertial.evaluate(raw_la, 16.0, dt);
    let inert_ra = rig.right_arm_inertial.evaluate(raw_ra, 16.0, dt);

    // 2. Step Active Ragdoll PD Muscle Controllers (`tau = kp * (target - theta) - kd * vel`)
    let tone = 1.0 - rig.muscle_relax * 0.78;
    let kp_spine = 88.0 * tone;
    let kd_spine = 14.5;
    let spine_acc = (inert_spine - rig.spine_angles) * kp_spine - rig.spine_ang_vel * kd_spine;
    rig.spine_ang_vel += spine_acc * dt;
    let spine_step = rig.spine_ang_vel * dt;
    rig.spine_angles = (rig.spine_angles + spine_step).clamp(Vec3::splat(-0.78), Vec3::splat(0.78));

    let head_target = -rig.spine_angles * 0.45; // Vestibular horizon-stabilizing neck reflex!
    let head_acc = (head_target - rig.head_angles) * (72.0 * tone) - rig.head_ang_vel * 12.5;
    rig.head_ang_vel += head_acc * dt;
    let head_step = rig.head_ang_vel * dt;
    rig.head_angles = (rig.head_angles + head_step).clamp(Vec3::splat(-0.68), Vec3::splat(0.68));

    let kp_arm = 76.0 * tone;
    let kd_arm = 11.5;
    let la_acc = (inert_la - rig.left_arm_angles) * kp_arm - rig.left_arm_vel * kd_arm;
    rig.left_arm_vel += la_acc * dt;
    let la_step = rig.left_arm_vel * dt;
    rig.left_arm_angles += la_step;

    let ra_acc = (inert_ra - rig.right_arm_angles) * kp_arm - rig.right_arm_vel * kd_arm;
    rig.right_arm_vel += ra_acc * dt;
    let ra_step = rig.right_arm_vel * dt;
    rig.right_arm_angles += ra_step;

    // 3. Analytical Two-Bone Leg IK for realistic foot placement & knee bending on pitching deck
    let stride = (horiz_spd / 4.0).clamp(0.0, 1.15);
    let p = rig.gait_phase;
    let l_step_z = -(p.sin()) * 0.34 * stride;
    let l_step_y = (p.cos()).max(0.0) * 0.16 * stride + (-deck_roll_slope.x * 0.18).max(0.0);
    let r_step_z = (p.sin()) * 0.34 * stride;
    let r_step_y = (-p.cos()).max(0.0) * 0.16 * stride + (deck_roll_slope.x * 0.18).max(0.0);

    let hip_l = Vec3::new(-0.16, 0.88, 0.0);
    let hip_r = Vec3::new(0.16, 0.88, 0.0);
    let foot_l_raw = Vec3::new(-0.17, 0.06 + l_step_y, l_step_z);
    let foot_r_raw = Vec3::new(0.17, 0.06 + r_step_y, r_step_z);

    let foot_l = rig.left_leg_inertial.evaluate(foot_l_raw, 18.0, dt);
    let foot_r = rig.right_leg_inertial.evaluate(foot_r_raw, 18.0, dt);

    // Pelvis dips slightly when bracing against storm roll or impacts
    let pelvis_dip = (deck_roll_slope.length() * 0.12 + rig.muscle_relax * 0.14).clamp(0.0, 0.22);
    let pelvis_pos = Vec3::new(0.0, 0.88 - pelvis_dip, 0.0);

    let (knee_l, eff_foot_l) = solve_two_bone_ik(
        hip_l - Vec3::Y * pelvis_dip,
        foot_l,
        0.43,
        0.43,
        Vec3::NEG_Z,
    );
    let (knee_r, eff_foot_r) = solve_two_bone_ik(
        hip_r - Vec3::Y * pelvis_dip,
        foot_r,
        0.43,
        0.43,
        Vec3::NEG_Z,
    );

    // 4. Write final bone matrices to Sailor's visual skeleton
    if let Ok(mut tf) = bone_transforms.get_mut(rig.pelvis_entity) {
        tf.translation = pelvis_pos;
    }
    let spine_rot = Quat::from_euler(
        EulerRot::YXZ,
        rig.spine_angles.y,
        rig.spine_angles.x,
        rig.spine_angles.z,
    );
    if let Ok(mut tf) = bone_transforms.get_mut(rig.torso_entity) {
        tf.translation = pelvis_pos + Vec3::Y * 0.04;
        tf.rotation = spine_rot;
    }
    if let Ok(mut tf) = bone_transforms.get_mut(rig.head_entity) {
        let chest_top = pelvis_pos + spine_rot * Vec3::new(0.0, 0.56, 0.0);
        tf.translation = chest_top;
        tf.rotation = spine_rot
            * Quat::from_euler(
                EulerRot::YXZ,
                rig.head_angles.y,
                rig.head_angles.x,
                rig.head_angles.z,
            );
    }

    // Left & Right Two-Segment Arms attached to rotating shoulders
    let shoulder_l = pelvis_pos + spine_rot * Vec3::new(-0.25, 0.48, 0.0);
    let shoulder_r = pelvis_pos + spine_rot * Vec3::new(0.25, 0.48, 0.0);

    let rot_la = spine_rot
        * Quat::from_euler(
            EulerRot::YXZ,
            rig.left_arm_angles.y,
            rig.left_arm_angles.x,
            rig.left_arm_angles.z,
        );
    let elbow_l = shoulder_l + rot_la * Vec3::new(0.0, -0.29, 0.0);
    let rot_la_fore = rot_la * Quat::from_rotation_x(-0.38 - rig.muscle_relax * 0.35);

    if let Ok(mut tf) = bone_transforms.get_mut(rig.arm_l_upper) {
        tf.translation = (shoulder_l + elbow_l) * 0.5;
        tf.rotation = rot_la;
    }
    if let Ok(mut tf) = bone_transforms.get_mut(rig.arm_l_lower) {
        let wrist_l = elbow_l + rot_la_fore * Vec3::new(0.0, -0.27, 0.0);
        tf.translation = (elbow_l + wrist_l) * 0.5;
        tf.rotation = rot_la_fore;
    }

    let rot_ra = spine_rot
        * Quat::from_euler(
            EulerRot::YXZ,
            rig.right_arm_angles.y,
            rig.right_arm_angles.x,
            rig.right_arm_angles.z,
        );
    let elbow_r = shoulder_r + rot_ra * Vec3::new(0.0, -0.29, 0.0);
    let rot_ra_fore = rot_ra * Quat::from_rotation_x(-0.38 - rig.muscle_relax * 0.35);

    if let Ok(mut tf) = bone_transforms.get_mut(rig.arm_r_upper) {
        tf.translation = (shoulder_r + elbow_r) * 0.5;
        tf.rotation = rot_ra;
    }
    if let Ok(mut tf) = bone_transforms.get_mut(rig.arm_r_lower) {
        let wrist_r = elbow_r + rot_ra_fore * Vec3::new(0.0, -0.27, 0.0);
        tf.translation = (elbow_r + wrist_r) * 0.5;
        tf.rotation = rot_ra_fore;
    }

    // Left & Right IK Thighs & Shins
    let hip_l_cur = hip_l - Vec3::Y * pelvis_dip;
    let hip_r_cur = hip_r - Vec3::Y * pelvis_dip;
    orient_limb_segment(&mut bone_transforms, rig.leg_l_upper, hip_l_cur, knee_l);
    orient_limb_segment(&mut bone_transforms, rig.leg_l_lower, knee_l, eff_foot_l);
    orient_limb_segment(&mut bone_transforms, rig.leg_r_upper, hip_r_cur, knee_r);
    orient_limb_segment(&mut bone_transforms, rig.leg_r_lower, knee_r, eff_foot_r);
}

fn orient_limb_segment(
    q: &mut Query<&mut Transform, (Without<SailorRig>, Without<crate::ship::ShipState>)>,
    entity: Entity,
    a: Vec3,
    b: Vec3,
) {
    if let Ok(mut tf) = q.get_mut(entity) {
        let dir = (b - a).normalize_or_zero();
        tf.translation = (a + b) * 0.5;
        if dir.length_squared() > 0.01 {
            tf.rotation = Quat::from_rotation_arc(Vec3::NEG_Y, dir);
        }
    }
}

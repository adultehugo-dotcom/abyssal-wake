use bevy::{
    audio::{AudioPlugin, PlaybackMode, SpatialScale, Volume},
    prelude::*,
};

use crate::{
    entities::AbyssalLeviathan,
    physics::PhysicalShockQueue,
    ship::ShipState,
    wave_field::{ABYSS_TRENCH_CENTER, ISLAND_CENTER, OceanWeather},
};

#[derive(Resource)]
pub struct MarineAudioBank {
    pub waves_calm: Handle<AudioSource>,
    pub storm_wind: Handle<AudioSource>,
    pub thunder: Handle<AudioSource>,
    pub engine_loop: Handle<AudioSource>,
    pub hull_creak: Handle<AudioSource>,
    pub sonar_ping: Handle<AudioSource>,
    pub winch_mech: Handle<AudioSource>,
    pub foghorn: Handle<AudioSource>,
    pub deep_anomaly: Handle<AudioSource>,
    pub leviathan_roar: Handle<AudioSource>,
    pub seagulls: Handle<AudioSource>,
    pub dark_drone: Handle<AudioSource>,
}

impl MarineAudioBank {
    pub fn load_all(asset_server: &AssetServer) -> Self {
        Self {
            waves_calm: asset_server.load("audio/ocean_waves_calm.ogg"),
            storm_wind: asset_server.load("audio/ocean_storm_wind.ogg"),
            thunder: asset_server.load("audio/thunder_distant.ogg"),
            engine_loop: asset_server.load("audio/boat_engine_loop.ogg"),
            hull_creak: asset_server.load("audio/hull_creak.ogg"),
            sonar_ping: asset_server.load("audio/sonar_ping.ogg"),
            winch_mech: asset_server.load("audio/winch_mechanism.ogg"),
            foghorn: asset_server.load("audio/foghorn_distant.ogg"),
            deep_anomaly: asset_server.load("audio/deep_sea_anomaly.ogg"),
            leviathan_roar: asset_server.load("audio/leviathan_roar.ogg"),
            seagulls: asset_server.load("audio/seagulls_ambient.ogg"),
            dark_drone: asset_server.load("audio/dark_ambient_drone.ogg"),
        }
    }

    pub fn all_handles(&self) -> [&Handle<AudioSource>; 12] {
        [
            &self.waves_calm,
            &self.storm_wind,
            &self.thunder,
            &self.engine_loop,
            &self.hull_creak,
            &self.sonar_ping,
            &self.winch_mech,
            &self.foghorn,
            &self.deep_anomaly,
            &self.leviathan_roar,
            &self.seagulls,
            &self.dark_drone,
        ]
    }
}

#[derive(Component, Clone, Copy)]
pub enum LoopingStem {
    CalmWaves,
    StormWind,
    BoatEngine,
    DarkDrone,
    Seagulls,
    DeepHydrophone,
}

#[derive(Resource, Default)]
pub struct AudioCooldowns {
    pub creak_cd: f32,
    pub winch_cd: f32,
    pub auto_sonar_cd: f32,
    pub muted: bool,
}

pub struct SpatialAudioAtmospherePlugin;

impl Plugin for SpatialAudioAtmospherePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioCooldowns>().add_systems(
            Update,
            update_dynamic_marine_audio.run_if(crate::loading::is_game_ready),
        );
    }
}

impl SpatialAudioAtmospherePlugin {
    pub fn spatial_scale() -> SpatialScale {
        SpatialScale::new(1.0 / 35.0)
    }

    pub fn audio_plugin_config() -> AudioPlugin {
        AudioPlugin {
            default_spatial_scale: Self::spatial_scale(),
            ..default()
        }
    }
}

pub(crate) fn setup_marine_audio_stems(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    existing_bank: Option<Res<MarineAudioBank>>,
) {
    let owned_bank;
    let bank: &MarineAudioBank = if let Some(ref b) = existing_bank {
        b
    } else {
        owned_bank = MarineAudioBank::load_all(&asset_server);
        &owned_bank
    };

    let stems = [
        (LoopingStem::CalmWaves, bank.waves_calm.clone()),
        (LoopingStem::StormWind, bank.storm_wind.clone()),
        (LoopingStem::BoatEngine, bank.engine_loop.clone()),
        (LoopingStem::DarkDrone, bank.dark_drone.clone()),
        (LoopingStem::Seagulls, bank.seagulls.clone()),
        (LoopingStem::DeepHydrophone, bank.deep_anomaly.clone()),
    ];

    // Start stems muted during loading; update_dynamic_marine_audio engages exact volumes once ready
    for (kind, handle) in stems {
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
            kind,
        ));
    }

    if existing_bank.is_none() {
        commands.insert_resource(MarineAudioBank::load_all(&asset_server));
    }
}

fn update_dynamic_marine_audio(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    bank: Res<MarineAudioBank>,
    mut cds: ResMut<AudioCooldowns>,
    mut weather: ResMut<OceanWeather>,
    shock_q: Res<PhysicalShockQueue>,
    ship_q: Query<(&Transform, &ShipState)>,
    mut lev_q: Query<&mut AbyssalLeviathan>,
    mut sinks_q: Query<(&LoopingStem, &mut AudioSink)>,
) {
    let dt = time.delta_secs();
    cds.creak_cd = (cds.creak_cd - dt).max(0.0);
    cds.winch_cd = (cds.winch_cd - dt).max(0.0);
    cds.auto_sonar_cd = (cds.auto_sonar_cd - dt).max(0.0);

    if keys.just_pressed(KeyCode::KeyM) {
        cds.muted = !cds.muted;
    }
    let master = if cds.muted { 0.0 } else { 1.0 };

    let (ship_pos, throttle, winch_d, winch_target, horn_just, sonar_just) = ship_q
        .iter()
        .next()
        .map(|(tf, st)| {
            (
                tf.translation,
                st.throttle,
                st.winch_depth,
                st.winch_target_depth,
                st.foghorn_blast_timer > 2.32,
                st.sonar_ping_timer > 1.52,
            )
        })
        .unwrap_or((Vec3::ZERO, 0.0, 0.0, 0.0, false, false));

    let storm_factor = ((weather.wind_speed_knots - 10.0) / 38.0).clamp(0.0, 1.0);
    let ship_xz = Vec2::new(ship_pos.x, ship_pos.z);
    let isl_prox = (1.0 - ship_xz.distance(ISLAND_CENTER) / 145.0).clamp(0.0, 1.0);
    let abyss_prox = (1.0 - ship_xz.distance(ABYSS_TRENCH_CENTER) / 185.0).clamp(0.0, 1.0);
    let hydrophone_gain = ((winch_d - 12.0) / 55.0).clamp(0.0, 0.72);

    // 1. Modulate continuous real recorded ambience stems
    for (stem, mut sink) in &mut sinks_q {
        match stem {
            LoopingStem::CalmWaves => {
                sink.set_volume(Volume::Linear(
                    (0.46 * (1.0 - storm_factor * 0.45)) * master,
                ));
            }
            LoopingStem::StormWind => {
                sink.set_volume(Volume::Linear(
                    (0.06 + storm_factor * 0.68 + weather.rain_intensity * 0.18) * master,
                ));
            }
            LoopingStem::BoatEngine => {
                let load = throttle.abs();
                sink.set_volume(Volume::Linear((0.12 + load * 0.42) * master));
                sink.set_speed(0.76 + load * 0.62);
            }
            LoopingStem::DarkDrone => {
                let dread = (0.16 + abyss_prox * 0.34 + weather.fog_density * 12.0).clamp(0.12, 0.55);
                sink.set_volume(Volume::Linear(dread * master));
            }
            LoopingStem::Seagulls => {
                let gull_v = (0.06 + isl_prox * 0.28) * (1.0 - storm_factor * 0.85).max(0.0);
                sink.set_volume(Volume::Linear(gull_v * master));
            }
            LoopingStem::DeepHydrophone => {
                sink.set_volume(Volume::Linear(hydrophone_gain * master));
            }
        }
    }

    if cds.muted {
        return;
    }

    // 2. Speed-of-sound delayed Thunderclap after Lightning!
    if let Some(rem) = &mut weather.pending_thunder_delay {
        *rem -= dt;
        if *rem <= 0.0 {
            let thunder_pos = ship_pos + weather.lightning_dir * 45.0;
            commands.spawn((
                AudioPlayer::new(bank.thunder.clone()),
                PlaybackSettings {
                    mode: PlaybackMode::Despawn,
                    volume: Volume::Linear(0.88),
                    spatial: true,
                    ..default()
                },
                Transform::from_translation(thunder_pos),
            ));
            weather.pending_thunder_delay = None;
        }
    }

    // 3. Hull Creaking when steep waves twist the trawler
    if shock_q.latest_hull_creak > 0.62 && cds.creak_cd <= 0.0 {
        cds.creak_cd = 3.8;
        commands.spawn((
            AudioPlayer::new(bank.hull_creak.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear((shock_q.latest_hull_creak * 0.45).min(0.75)),
                spatial: true,
                ..default()
            },
            Transform::from_translation(ship_pos),
        ));
    }

    // 4. Manual Sonar Ping (`R`) & Maritime Foghorn (`G`)
    if sonar_just || keys.just_pressed(KeyCode::KeyR) {
        commands.spawn((
            AudioPlayer::new(bank.sonar_ping.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(0.62),
                ..default()
            },
        ));
    }
    if horn_just || keys.just_pressed(KeyCode::KeyG) {
        commands.spawn((
            AudioPlayer::new(bank.foghorn.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(0.85),
                ..default()
            },
        ));
    }

    // 5. Stern Winch Chain Clanking while cable moves
    if (winch_target - winch_d).abs() > 0.35 && cds.winch_cd <= 0.0 {
        cds.winch_cd = 4.5;
        commands.spawn((
            AudioPlayer::new(bank.winch_mech.clone()),
            PlaybackSettings {
                mode: PlaybackMode::Despawn,
                volume: Volume::Linear(0.55),
                spatial: true,
                ..default()
            },
            Transform::from_translation(ship_pos + Vec3::new(0.0, 1.5, 5.5)),
        ));
    }

    // 6. 3D Spatialized Leviathan Roar + Proximity Sonar Alarm!
    if let Some(mut lev) = lev_q.iter_mut().next() {
        let d_lev = lev.head_pos.distance(ship_pos);
        if lev.roar_triggered {
            lev.roar_triggered = false;
            commands.spawn((
                AudioPlayer::new(bank.leviathan_roar.clone()),
                PlaybackSettings {
                    mode: PlaybackMode::Despawn,
                    volume: Volume::Linear(0.95),
                    speed: 0.82,
                    spatial: true,
                    ..default()
                },
                Transform::from_translation(lev.head_pos),
            ));
        }
        if d_lev < 38.0 && cds.auto_sonar_cd <= 0.0 {
            cds.auto_sonar_cd = 3.2;
            commands.spawn((
                AudioPlayer::new(bank.sonar_ping.clone()),
                PlaybackSettings {
                    mode: PlaybackMode::Despawn,
                    volume: Volume::Linear(0.42),
                    speed: 1.25,
                    ..default()
                },
            ));
        }
    }
}

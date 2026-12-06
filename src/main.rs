mod animation;
mod audio;
mod entities;
mod hud;
mod loading;
mod ocean;
mod physics;
mod player;
mod procedural_meshes;
mod ship;
mod wave_field;

use bevy::{
    asset::AssetMetaCheck,
    prelude::*,
    window::{PresentMode, WindowResolution},
};

use animation::HybridAnimationPlugin;
use audio::SpatialAudioAtmospherePlugin;
use entities::MarineEntitiesPlugin;
use hud::MarineHudPlugin;
use loading::GameLoadingPlugin;
use ocean::OceanWeatherPlugin;
use physics::PhysicsWorldPlugin;
use player::PlayerCameraPlugin;
use procedural_meshes::ProceduralAssetsPlugin;
use ship::ShipAndExploitationPlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "ABYSSAL WAKE — Exploration & Exploitation Marine".into(),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: PresentMode::AutoVsync,
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    // Prevents 404 `.meta` HTTP probes when serving WASM preview over static HTTP!
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(SpatialAudioAtmospherePlugin::audio_plugin_config()),
        )
        // Deterministic 60 Hz FixedUpdate for Rapier3D Buoyancy, IK, Inertialization & Active Ragdoll
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_plugins((
            GameLoadingPlugin,
            ProceduralAssetsPlugin,
            OceanWeatherPlugin,
            PhysicsWorldPlugin,
            HybridAnimationPlugin,
            ShipAndExploitationPlugin,
            PlayerCameraPlugin,
            MarineEntitiesPlugin,
            SpatialAudioAtmospherePlugin,
            MarineHudPlugin,
        ))
        .run();
}

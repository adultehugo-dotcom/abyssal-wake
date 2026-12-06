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

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function get_configured_asset_path() {
    if (typeof window !== 'undefined' && typeof window.__ABYSSAL_ASSET_PATH === 'string') {
        return window.__ABYSSAL_ASSET_PATH;
    }
    return 'assets';
}
")]
extern "C" {
    fn get_configured_asset_path() -> String;
}

fn resolve_asset_file_path() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        get_configured_asset_path()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        "assets".into()
    }
}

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
                    file_path: resolve_asset_file_path(),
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

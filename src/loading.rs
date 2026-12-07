use bevy::{
    asset::LoadState,
    ecs::system::SystemParam,
    prelude::*,
    shader::Shader,
};

use crate::{
    animation::{SailorRig, SegmentedSpine},
    audio::{LoopingStem, MarineAudioBank},
    entities::{AbyssalLeviathan, AerialCreature, FishBoid, SeaTurtle},
    hud::{MarineHudRoot, SonarBlipKind, TelemetryText},
    ocean::{OceanSurfaceFollow, SkyDomeFollow, SunMoonLight},
    physics::RapierSim,
    player::{MarineCameraRig, SailorController},
    procedural_meshes::{ExternalPropsLoaded, ProceduralPalette},
    ship::{BowSearchlight, FloatingSignalBuoy, HelmWheelVisual, LighthouseBeacon, ShipState, WinchDrumVisual},
};

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = "
export function dom_has_boot_overlay() {
    return typeof document !== 'undefined' && Boolean(document.getElementById('boot-overlay'));
}
export function push_boot_telemetry_to_dom(json_str) {
    if (typeof window !== 'undefined' && typeof window.__abyssalWakeReportProgress === 'function') {
        try { window.__abyssalWakeReportProgress(json_str); } catch (_) {}
    }
}
")]
extern "C" {
    fn dom_has_boot_overlay() -> bool;
    fn push_boot_telemetry_to_dom(json_str: &str);
}

#[inline]
fn has_external_dom_overlay() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        dom_has_boot_overlay()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

pub const NUM_PRINCIPAL_CHECKS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CheckStatus {
    Pending,
    Active,
    Passed,
    Warning,
}

impl CheckStatus {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Active => "active",
            Self::Passed => "passed",
            Self::Warning => "warning",
        }
    }

    pub fn badge_text(self) -> &'static str {
        match self {
            Self::Pending => "[ · ]",
            Self::Active => "[ ~ ]",
            Self::Passed => "[ ✓ ]",
            Self::Warning => "[ ! ]",
        }
    }

    pub fn badge_color(self) -> Color {
        match self {
            Self::Pending => Color::srgba(0.45, 0.56, 0.64, 0.72),
            Self::Active => Color::srgb(0.95, 0.74, 0.30),
            Self::Passed => Color::srgb(0.22, 0.88, 0.60),
            Self::Warning => Color::srgb(0.94, 0.45, 0.34),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PrincipalCheck {
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub id: &'static str,
    pub label: &'static str,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Resource)]
pub struct BootState {
    pub ready: bool,
    pub overlay_despawned: bool,
    pub fade_timer: f32,
    pub stage_idx: usize,
    pub stage_dispatched: bool,
    pub stage_elapsed: f32,
    pub elapsed_secs: f32,
    pub target_progress: f32,
    pub displayed_progress: f32,
    pub prev_progress_sample: f32,
    pub smoothed_rate: f32,
    pub smoothed_eta_secs: f32,
    pub active_actions: [String; 3],
    pub checks: [PrincipalCheck; NUM_PRINCIPAL_CHECKS],
    pub ocean_shader_handle: Handle<Shader>,
    pub sky_shader_handle: Handle<Shader>,
    pub hud_font_handle: Handle<Font>,
    pub _ui_font_keepalive: Handle<Font>,
}

/// Run condition gating all live gameplay systems until the boot & verification sequence completes.
pub fn is_game_ready(boot: Option<Res<BootState>>) -> bool {
    boot.is_some_and(|b| b.ready)
}

#[derive(Component)]
struct LoadingBootCamera;

#[derive(Component)]
struct LoadingScreenRoot;

#[derive(Component)]
struct LoadingCardPanel;

#[derive(Component)]
struct LoadingPhaseBadgeText;

#[derive(Component)]
struct LoadingPercentText;

#[derive(Component)]
struct LoadingTimingText;

#[derive(Component)]
struct LoadingProgressBarFill;

#[derive(Component)]
struct LoadingActiveActionsText;

#[derive(Component)]
struct LoadingCheckBadgeText(usize);

#[derive(Component)]
struct LoadingCheckLabelText(usize);

#[derive(Component)]
struct LoadingCheckDetailText(usize);

pub struct GameLoadingPlugin;

impl Plugin for GameLoadingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, init_boot_sequence_and_ui)
            .add_systems(
                Update,
                (
                    advance_boot_sequence_and_checks,
                    sync_native_loading_ui,
                )
                    .chain(),
            );
    }
}

fn initial_checks() -> [PrincipalCheck; NUM_PRINCIPAL_CHECKS] {
    [
        PrincipalCheck {
            id: "engine_gpu",
            label: "Moteur Bevy 0.20 & Pipeline WGPU / HDR",
            status: CheckStatus::Active,
            detail: "Initialisation...".into(),
        },
        PrincipalCheck {
            id: "procedural_pbr",
            label: "Acier Riveté PBR & Maillages Procéduraux",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "ocean_shader",
            label: "Océan WebGL2, Dôme Céleste & Shaders WESL",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "rapier_physics",
            label: "Physique Rapier3D SIMD & Bathymétrie",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "ship_island",
            label: "Nautilus IV, Phare, Bouées & Props CC0",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "sailor_camera",
            label: "Marin (IK / Active Ragdoll) & Timonerie",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "marine_fauna",
            label: "Écosystème, Horreur & Léviathan Abyssal",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
        PrincipalCheck {
            id: "audio_hud_sonar",
            label: "Audio Spatial 3D (12 pistes) & Sonar CRT",
            status: CheckStatus::Pending,
            detail: "En attente".into(),
        },
    ]
}

fn init_boot_sequence_and_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    #[cfg(not(target_arch = "wasm32"))] mut fonts: ResMut<Assets<Font>>,
) {
    let ocean_shader_handle: Handle<Shader> = asset_server.load("shaders/ocean.wesl");
    let sky_shader_handle: Handle<Shader> = asset_server.load("shaders/sky.wesl");
    let hud_font_handle: Handle<Font> = asset_server.load("fonts/DejaVuSans.ttf");
    commands.insert_resource(MarineAudioBank::load_all(&asset_server));

    // On native desktop, load DejaVuSans synchronously from disk for Frame-0 full French Unicode & checkmarks
    #[cfg(not(target_arch = "wasm32"))]
    let ui_font_handle: Handle<Font> = std::fs::read("assets/fonts/DejaVuSans.ttf")
        .ok()
        .map(|bytes| fonts.add(Font::from_bytes(bytes)))
        .unwrap_or_else(|| hud_font_handle.clone());

    #[cfg(target_arch = "wasm32")]
    let ui_font_handle: Handle<Font> = hud_font_handle.clone();

    commands.spawn((
        Name::new("LoadingBootCamera"),
        Camera3d::default(),
        Transform::from_xyz(0.0, 5.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        LoadingBootCamera,
    ));

    let checks = initial_checks();

    if !has_external_dom_overlay() {
        spawn_native_loading_overlay(&mut commands, &ui_font_handle, &checks);
    }

    let boot = BootState {
        ready: false,
        overlay_despawned: false,
        fade_timer: 0.0,
        stage_idx: 0,
        stage_dispatched: false,
        stage_elapsed: 0.0,
        elapsed_secs: 0.0,
        target_progress: 0.03,
        displayed_progress: 0.02,
        prev_progress_sample: 0.02,
        smoothed_rate: 0.52,
        smoothed_eta_secs: 1.9,
        active_actions: [
            "Initialisation du moteur Bevy 0.20, pipeline WGPU HDR et horloge fixe 60 Hz...".into(),
            "Préchargement parallèle des shaders WESL (océan + ciel) et des 12 pistes audio".into(),
            "Flux I/O Assets : démarrage du serveur d'assets...".into(),
        ],
        checks,
        ocean_shader_handle,
        sky_shader_handle,
        hud_font_handle,
        _ui_font_keepalive: ui_font_handle,
    };

    #[cfg(target_arch = "wasm32")]
    emit_wasm_telemetry(&boot);

    commands.insert_resource(boot);
}

fn spawn_native_loading_overlay(
    commands: &mut Commands,
    ui_font: &Handle<Font>,
    checks: &[PrincipalCheck; NUM_PRINCIPAL_CHECKS],
) {
    let make_font = |sz: f32| TextFont {
        font: ui_font.clone().into(),
        font_size: bevy::text::FontSize::Px(sz),
        ..default()
    };

    commands
        .spawn((
            Name::new("NativeLoadingOverlay"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(20.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.024, 0.047, 0.071, 0.98)),
            GlobalZIndex(120),
            LoadingScreenRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(92.0),
                    max_width: Val::Px(790.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(24.0)),
                    row_gap: Val::Px(16.0),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.039, 0.078, 0.114, 0.96)),
                BorderColor::all(Color::srgba(0.32, 0.62, 0.72, 0.34)),
                LoadingCardPanel,
            ))
            .with_children(|card| {
                // 1. Header: Title + Stage Badge
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|header| {
                    header
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|titles| {
                            titles.spawn((
                                Text::new("ABYSSAL WAKE"),
                                make_font(22.0),
                                TextColor(Color::srgb(0.48, 0.85, 0.93)),
                            ));
                            titles.spawn((
                                Text::new("NAUTILUS IV — INITIALISATION & DIAGNOSTIC DES SYSTÈMES MARINS"),
                                make_font(11.0),
                                TextColor(Color::srgb(0.58, 0.71, 0.78)),
                            ));
                        });

                    header
                        .spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(4.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.06, 0.13, 0.18, 0.9)),
                            BorderColor::all(Color::srgba(0.32, 0.64, 0.74, 0.42)),
                        ))
                        .with_children(|badge| {
                            badge.spawn((
                                Text::new("ÉTAPE 1 / 8"),
                                make_font(11.0),
                                TextColor(Color::srgb(0.64, 0.87, 0.94)),
                                LoadingPhaseBadgeText,
                            ));
                        });
                });

                // 2. Progress Bar + Percentage + Estimated Time (ETA)
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    ..default()
                })
                .with_children(|prog_sec| {
                    prog_sec
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|top_row| {
                            top_row.spawn((
                                Text::new("Progression globale : 2 %"),
                                make_font(13.5),
                                TextColor(Color::srgb(0.90, 0.95, 0.98)),
                                LoadingPercentText,
                            ));
                            top_row.spawn((
                                Text::new("Temps estimé : ~1.9 s  |  Écoulé : 0.0 s"),
                                make_font(12.0),
                                TextColor(Color::srgb(0.66, 0.82, 0.89)),
                                LoadingTimingText,
                            ));
                        });

                    // Track
                    prog_sec
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(12.0),
                                border: UiRect::all(Val::Px(1.0)),
                                border_radius: BorderRadius::all(Val::Px(6.0)),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.02, 0.045, 0.07, 0.95)),
                            BorderColor::all(Color::srgba(0.26, 0.52, 0.62, 0.40)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                Node {
                                    width: Val::Percent(2.0),
                                    height: Val::Percent(100.0),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.27, 0.78, 0.88)),
                                LoadingProgressBarFill,
                            ));
                        });
                });

                // 3. Active Actions Console
                card.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(12.0)),
                        row_gap: Val::Px(5.0),
                        border: UiRect::all(Val::Px(1.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.022, 0.046, 0.070, 0.94)),
                    BorderColor::all(Color::srgba(0.24, 0.48, 0.58, 0.32)),
                ))
                .with_children(|act_box| {
                    act_box.spawn((
                        Text::new("ACTIONS ACTIVES EN COURS"),
                        make_font(10.5),
                        TextColor(Color::srgb(0.95, 0.76, 0.34)),
                    ));
                    act_box.spawn((
                        Text::new(""),
                        make_font(11.5),
                        TextColor(Color::srgb(0.84, 0.91, 0.95)),
                        LoadingActiveActionsText,
                    ));
                });

                // 4. Principal Elements Checklist
                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    ..default()
                })
                .with_children(|chk_sec| {
                    chk_sec.spawn((
                        Text::new("CONTRÔLE DES ÉLÉMENTS PRINCIPAUX"),
                        make_font(10.5),
                        TextColor(Color::srgb(0.56, 0.74, 0.82)),
                    ));

                    for (idx, item) in checks.iter().enumerate() {
                        chk_sec
                            .spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.028, 0.058, 0.086, 0.85)),
                                BorderColor::all(Color::srgba(0.20, 0.40, 0.48, 0.25)),
                            ))
                            .with_children(|row| {
                                row.spawn(Node {
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(8.0),
                                    ..default()
                                })
                                .with_children(|left| {
                                    left.spawn((
                                        Text::new(item.status.badge_text()),
                                        make_font(11.5),
                                        TextColor(item.status.badge_color()),
                                        LoadingCheckBadgeText(idx),
                                    ));
                                    left.spawn((
                                        Text::new(item.label),
                                        make_font(11.5),
                                        TextColor(Color::srgb(0.86, 0.92, 0.96)),
                                        LoadingCheckLabelText(idx),
                                    ));
                                });

                                row.spawn((
                                    Text::new(item.detail.clone()),
                                    make_font(11.0),
                                    TextColor(Color::srgb(0.58, 0.72, 0.79)),
                                    LoadingCheckDetailText(idx),
                                ));
                            });
                    }
                });
            });
        });
}

#[derive(SystemParam)]
struct BootVerificationParams<'w, 's> {
    windows: Query<'w, 's, Entity, With<Window>>,
    boot_cam_q: Query<'w, 's, Entity, With<LoadingBootCamera>>,
    palette: Option<Res<'w, ProceduralPalette>>,
    ext_props: Res<'w, ExternalPropsLoaded>,
    images: Res<'w, Assets<Image>>,
    std_materials: Res<'w, Assets<StandardMaterial>>,
    meshes: Res<'w, Assets<Mesh>>,
    ocean_q: Query<'w, 's, Entity, With<OceanSurfaceFollow>>,
    sky_q: Query<'w, 's, Entity, With<SkyDomeFollow>>,
    sun_q: Query<'w, 's, Entity, With<SunMoonLight>>,
    rapier: Option<Res<'w, RapierSim>>,
    ship_q: Query<'w, 's, &'static ShipState>,
    buoys_q: Query<'w, 's, Entity, With<FloatingSignalBuoy>>,
    ship_parts_q: Query<
        'w,
        's,
        (
            Option<&'static HelmWheelVisual>,
            Option<&'static WinchDrumVisual>,
            Option<&'static BowSearchlight>,
            Option<&'static LighthouseBeacon>,
        ),
    >,
    sailor_q: Query<'w, 's, (&'static SailorController, &'static SailorRig)>,
    cam_q: Query<'w, 's, &'static MarineCameraRig>,
    fauna_q: Query<
        'w,
        's,
        (
            Option<&'static FishBoid>,
            Option<&'static SeaTurtle>,
            Option<&'static AerialCreature>,
        ),
    >,
    lev_q: Query<'w, 's, &'static SegmentedSpine, With<AbyssalLeviathan>>,
    audio_bank: Option<Res<'w, MarineAudioBank>>,
    stems_q: Query<'w, 's, &'static LoopingStem>,
    hud_telemetry_q: Query<'w, 's, Entity, With<TelemetryText>>,
    hud_blips_q: Query<'w, 's, Entity, With<SonarBlipKind>>,
    hud_root_q: Query<'w, 's, &'static mut Visibility, With<MarineHudRoot>>,
}

fn asset_state_counts(
    asset_server: &AssetServer,
    boot: &BootState,
    audio_bank: Option<&MarineAudioBank>,
) -> (usize, usize, usize, usize, bool, bool) {
    let ocean_loaded = matches!(
        asset_server.get_load_state(&boot.ocean_shader_handle),
        Some(LoadState::Loaded)
    );
    let ocean_failed = matches!(
        asset_server.get_load_state(&boot.ocean_shader_handle),
        Some(LoadState::Failed(_))
    );

    let sky_loaded = matches!(
        asset_server.get_load_state(&boot.sky_shader_handle),
        Some(LoadState::Loaded)
    );
    let sky_failed = matches!(
        asset_server.get_load_state(&boot.sky_shader_handle),
        Some(LoadState::Failed(_))
    );

    let font_loaded = matches!(
        asset_server.get_load_state(&boot.hud_font_handle),
        Some(LoadState::Loaded)
    );
    let font_failed = matches!(
        asset_server.get_load_state(&boot.hud_font_handle),
        Some(LoadState::Failed(_))
    );

    let mut audio_loaded = 0usize;
    let mut audio_failed = 0usize;
    if let Some(bank) = audio_bank {
        for handle in bank.all_handles() {
            match asset_server.get_load_state(handle) {
                Some(LoadState::Loaded) => audio_loaded += 1,
                Some(LoadState::Failed(_)) => audio_failed += 1,
                _ => {}
            }
        }
    }

    let total_tracked = 15usize; // 2 WESL shaders (ocean + sky) + 1 TTF font + 12 OGG audio recordings
    let loaded_total =
        usize::from(ocean_loaded) + usize::from(sky_loaded) + usize::from(font_loaded) + audio_loaded;
    let failed_total =
        usize::from(ocean_failed) + usize::from(sky_failed) + usize::from(font_failed) + audio_failed;
    let both_shaders_done = (ocean_loaded || ocean_failed) && (sky_loaded || sky_failed);
    (
        loaded_total,
        failed_total,
        total_tracked,
        audio_loaded,
        both_shaders_done,
        font_loaded || font_failed,
    )
}

fn advance_boot_sequence_and_checks(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut boot: ResMut<BootState>,
    mut check_params: BootVerificationParams,
    overlay_q: Query<Entity, With<LoadingScreenRoot>>,
) {
    let real_dt = time.delta_secs().max(0.001);
    let anim_dt = real_dt.min(0.08);

    if boot.ready {
        if !boot.overlay_despawned {
            boot.fade_timer += anim_dt;
            if has_external_dom_overlay() || boot.fade_timer >= 0.44 {
                for e in &overlay_q {
                    commands.entity(e).despawn();
                }
                boot.overlay_despawned = true;
            }
        }
        return;
    }

    boot.elapsed_secs += real_dt;
    boot.stage_elapsed += real_dt;

    let min_dwell = if cfg!(target_arch = "wasm32") {
        0.11
    } else {
        0.16
    };

    let (assets_loaded, assets_failed, assets_total, audio_loaded, shaders_done, font_done) =
        asset_state_counts(&asset_server, &boot, check_params.audio_bank.as_deref());

    boot.active_actions[2] = format!(
        "Flux I/O Assets : {}/{} prêts (Audio Vorbis {}/12 • Police {} • Shaders WESL {})",
        assets_loaded,
        assets_total,
        audio_loaded.min(12),
        if font_done { "OK" } else { "charg." },
        if shaders_done { "2/2 OK" } else { "charg." },
    );

    match boot.stage_idx {
        0 => {
            boot.checks[0].status = CheckStatus::Active;
            boot.checks[0].detail = "Vérification WGPU & horloge 60 Hz...".into();
            boot.active_actions[0] =
                "Initialisation du moteur Bevy 0.20, pipeline WGPU HDR et boucle fixe 60 Hz...".into();
            boot.active_actions[1] =
                "Contrôle de la surface d'affichage et des allocateurs de ressources GPU".into();

            let win_ok = !check_params.windows.is_empty();
            if win_ok && boot.stage_elapsed >= min_dwell {
                boot.checks[0].status = CheckStatus::Passed;
                boot.checks[0].detail = "OK • Boucle 60 Hz & HDR prêt".into();
                advance_to_next_stage(&mut boot, 1);
            }
        }
        1 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[1].status = CheckStatus::Active;
                boot.checks[1].detail = "Tôles rivetées PBR & cônes...".into();
                boot.active_actions[0] =
                    "Synthèse des textures procédurales (acier riveté rouillé, radar CRT, granit, teck)...".into();
                boot.active_actions[1] =
                    "Création des matériaux PBR marins, faisceaux volumétriques et maillages faune".into();
                commands.run_system_cached(crate::procedural_meshes::init_procedural_palette);
            } else if check_params.palette.is_some() && boot.stage_elapsed >= min_dwell {
                let mat_count = check_params.std_materials.len();
                let img_count = check_params.images.len();
                let mesh_count = check_params.meshes.len();
                boot.checks[1].status = CheckStatus::Passed;
                boot.checks[1].detail =
                    format!("OK • {img_count} tex., {mat_count} mat. PBR, {mesh_count} meshes");
                advance_to_next_stage(&mut boot, 2);
            }
        }
        2 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[2].status = CheckStatus::Active;
                boot.checks[2].detail = "Clipmap, Ciel & Shaders WebGL2...".into();
                boot.active_actions[0] =
                    "Construction du clipmap océanique WebGL2 (860 m) et du dôme céleste crépusculaire...".into();
                boot.active_actions[1] =
                    "Compilation des shaders autonomes shaders/ocean.wesl & shaders/sky.wesl (<= 3 UBO)".into();
                commands.run_system_cached(crate::ocean::setup_ocean_and_sky);
            } else {
                let ocean_and_sky_spawned = !check_params.ocean_q.is_empty()
                    && !check_params.sky_q.is_empty()
                    && !check_params.sun_q.is_empty();
                let timed_out = boot.stage_elapsed > 4.5;
                if ocean_and_sky_spawned && (shaders_done || timed_out) && boot.stage_elapsed >= min_dwell {
                    let any_shader_failed = matches!(
                        asset_server.get_load_state(&boot.ocean_shader_handle),
                        Some(LoadState::Failed(_))
                    ) || matches!(
                        asset_server.get_load_state(&boot.sky_shader_handle),
                        Some(LoadState::Failed(_))
                    );
                    if any_shader_failed {
                        boot.checks[2].status = CheckStatus::Warning;
                        boot.checks[2].detail = "Partiel • Erreur chargement WESL".into();
                    } else {
                        boot.checks[2].status = CheckStatus::Passed;
                        boot.checks[2].detail = "OK • Océan + Dôme Céleste WESL prêts".into();
                    }
                    advance_to_next_stage(&mut boot, 3);
                }
            }
        }
        3 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[3].status = CheckStatus::Active;
                boot.checks[3].detail = "Trimesh côtier & hydrostatique...".into();
                boot.active_actions[0] =
                    "Génération du monde physique Rapier3D SIMD & collider trimesh de l'île (220×220 m)...".into();
                boot.active_actions[1] =
                    "Calibration des 12 capteurs hydrostatiques de flottabilité sous coque (18,5 t)".into();
                commands.run_system_cached(crate::physics::init_rapier_marine_world);
            } else if let Some(sim) = check_params.rapier.as_deref() {
                let body_ok = sim.world.bodies.contains(sim.ship_body);
                let col_count = sim.world.colliders.len();
                if body_ok && col_count >= 3 && boot.stage_elapsed >= min_dwell {
                    boot.checks[3].status = CheckStatus::Passed;
                    boot.checks[3].detail =
                        format!("OK • {col_count} colliders & corps 18,5 t");
                    advance_to_next_stage(&mut boot, 4);
                }
            }
        }
        4 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[4].status = CheckStatus::Active;
                boot.checks[4].detail = "Timonerie acier, Phare, Bouées & CC0...".into();
                boot.active_actions[0] =
                    "Assemblage de la coque bicolore, timonerie rivetée vitrée, lampes sodium & cônes...".into();
                boot.active_actions[1] =
                    "Déploiement du Phare volumétrique, des 7 bouées lumineuses et des props 3D CC0".into();
                commands.run_system_cached(crate::ship::spawn_trawler_ship);
                commands.run_system_cached(crate::ship::spawn_island_pier_and_lighthouse);
            } else {
                let ship_ok = !check_params.ship_q.is_empty();
                if ship_ok && !check_params.ext_props.0 {
                    commands.run_system_cached(crate::procedural_meshes::spawn_default_external_props);
                }
                let buoy_count = check_params.buoys_q.iter().count();
                let (mut wheel_ok, mut winch_ok, mut light_ok, mut beacon_ok) =
                    (false, false, false, false);
                for (w, wi, l, b) in &check_params.ship_parts_q {
                    wheel_ok |= w.is_some();
                    winch_ok |= wi.is_some();
                    light_ok |= l.is_some();
                    beacon_ok |= b.is_some();
                }
                if ship_ok
                    && check_params.ext_props.0
                    && wheel_ok
                    && winch_ok
                    && light_ok
                    && beacon_ok
                    && buoy_count >= 7
                    && boot.stage_elapsed >= min_dwell
                {
                    boot.checks[4].status = CheckStatus::Passed;
                    boot.checks[4].detail =
                        format!("OK • Timonerie, Phare, {buoy_count} bouées & CC0");
                    advance_to_next_stage(&mut boot, 5);
                }
            }
        }
        5 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[5].status = CheckStatus::Active;
                boot.checks[5].detail = "Calibration IK, Ragdoll & Caméra...".into();
                boot.active_actions[0] =
                    "Articulation du marin hybride (Two-Bone IK, Inertialization C¹, Active Ragdoll PD)...".into();
                boot.active_actions[1] =
                    "Activation de la caméra marine HDR (ACES Tonemapping, Bloom, brume exponentielle)".into();
                for cam_e in &check_params.boot_cam_q {
                    commands.entity(cam_e).despawn();
                }
                commands.run_system_cached(crate::player::spawn_sailor_and_camera);
            } else {
                let sailor_ok = check_params
                    .sailor_q
                    .iter()
                    .next()
                    .is_some_and(|(_, rig)| rig.pelvis_entity != Entity::PLACEHOLDER);
                let cam_ok = !check_params.cam_q.is_empty();
                if sailor_ok && cam_ok && boot.stage_elapsed >= min_dwell {
                    boot.checks[5].status = CheckStatus::Passed;
                    boot.checks[5].detail = "OK • Rig 11 os IK/PD & Caméra HDR".into();
                    advance_to_next_stage(&mut boot, 6);
                }
            }
        }
        6 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[6].status = CheckStatus::Active;
                boot.checks[6].detail = "Déploiement faune & Léviathan...".into();
                boot.active_actions[0] =
                    "Déploiement des 4 bancs de poissons (144 boids), tortues marines et oiseaux d'orage...".into();
                boot.active_actions[1] =
                    "Initialisation de la colonne vertébrale à 28 segments du Léviathan dans la fosse".into();
                commands.run_system_cached(crate::entities::spawn_fish_schools);
                commands.run_system_cached(crate::entities::spawn_sea_turtles);
                commands.run_system_cached(crate::entities::spawn_aerial_entities);
                commands.run_system_cached(crate::entities::spawn_loch_ness_leviathan);
            } else {
                let (mut fish_n, mut turtle_n, mut aerial_n) = (0usize, 0usize, 0usize);
                for (f, t, a) in &check_params.fauna_q {
                    if f.is_some() {
                        fish_n += 1;
                    }
                    if t.is_some() {
                        turtle_n += 1;
                    }
                    if a.is_some() {
                        aerial_n += 1;
                    }
                }
                let lev_segs = check_params
                    .lev_q
                    .iter()
                    .next()
                    .map(|s| s.segment_entities.len())
                    .unwrap_or(0);
                if fish_n >= 144 && turtle_n > 0 && aerial_n > 0 && lev_segs >= 28 && boot.stage_elapsed >= min_dwell {
                    boot.checks[6].status = CheckStatus::Passed;
                    boot.checks[6].detail =
                        format!("OK • {fish_n} poissons, {turtle_n} tortues, Léviathan {lev_segs} seg.");
                    advance_to_next_stage(&mut boot, 7);
                }
            }
        }
        7 => {
            if !boot.stage_dispatched {
                boot.stage_dispatched = true;
                boot.checks[7].status = CheckStatus::Active;
                boot.checks[7].detail = "Chargement 12 pistes Vorbis & Sonar...".into();
                boot.active_actions[0] =
                    "Chargement et décodage Vorbis des 12 enregistrements marins & hydrophone NOAA...".into();
                boot.active_actions[1] =
                    "Calibration de l'instrumentation télémétrique et du Sonar bathymétrique 210 m".into();
                commands.run_system_cached(crate::audio::setup_marine_audio_stems);
                commands.run_system_cached(crate::hud::spawn_marine_hud);
            } else {
                let stems_count = check_params.stems_q.iter().count();
                let hud_ok = !check_params.hud_telemetry_q.is_empty();
                let blips_count = check_params.hud_blips_q.iter().count();

                let mut audio_ok = 0usize;
                let mut audio_err = 0usize;
                if let Some(bank) = check_params.audio_bank.as_deref() {
                    for h in bank.all_handles() {
                        match asset_server.get_load_state(h) {
                            Some(LoadState::Loaded) => audio_ok += 1,
                            Some(LoadState::Failed(_)) => audio_err += 1,
                            _ => {}
                        }
                    }
                }

                boot.checks[7].detail =
                    format!("Audio {audio_ok}/12 • Sonar {blips_count}/7 échos...");
                boot.active_actions[0] = format!(
                    "Décodage Vorbis de la banque audio spatiale 3D ({audio_ok}/12 pistes prêtes)..."
                );

                let all_audio_settled = check_params.audio_bank.is_some() && (audio_ok + audio_err >= 12);
                let timed_out = boot.stage_elapsed > 7.5;

                if stems_count >= 6
                    && hud_ok
                    && blips_count >= 7
                    && ((all_audio_settled && font_done) || timed_out)
                    && boot.stage_elapsed >= min_dwell
                {
                    if audio_err > 0 || !all_audio_settled {
                        boot.checks[7].status = CheckStatus::Warning;
                        boot.checks[7].detail =
                            format!("Partiel • {audio_ok}/12 pistes & Sonar {blips_count} échos");
                    } else {
                        boot.checks[7].status = CheckStatus::Passed;
                        boot.checks[7].detail =
                            format!("OK • 12/12 pistes 3D & Sonar ({blips_count} échos)");
                    }
                    advance_to_next_stage(&mut boot, 8);
                }
            }
        }
        _ => {
            // All 8 principal checks completed: reveal HUD and engage gameplay!
            boot.target_progress = 1.0;
            boot.displayed_progress = 1.0;
            boot.smoothed_eta_secs = 0.0;
            boot.active_actions[0] =
                "Tous les systèmes principaux du Nautilus IV sont vérifiés et opérationnels.".into();
            boot.active_actions[1] = "Ouverture du poste de barre et activation de la télémétrie...".into();
            boot.active_actions[2] = format!(
                "Bilan I/O : {}/{} assets vérifiés ({} avertissement)",
                assets_loaded, assets_total, assets_failed
            );

            for mut vis in &mut check_params.hud_root_q {
                *vis = Visibility::Inherited;
            }
            boot.ready = true;

            #[cfg(target_arch = "wasm32")]
            emit_wasm_telemetry(&boot);
            return;
        }
    }

    // Compute blended progress (72% staged subsystem verification + 28% async asset completion)
    let stage_frac = (boot.stage_idx as f32
        + (boot.stage_elapsed / (min_dwell * 1.35)).clamp(0.0, 0.88))
        / (NUM_PRINCIPAL_CHECKS as f32);
    let asset_frac = (assets_loaded + assets_failed) as f32 / (assets_total as f32);
    let computed = (stage_frac * 0.72 + asset_frac * 0.28).clamp(0.02, 0.99);
    boot.target_progress = boot.target_progress.max(computed);

    // Smooth visual progress bar advance
    let step_lerp = (anim_dt * 11.0).clamp(0.0, 1.0);
    boot.displayed_progress = boot
        .displayed_progress
        .lerp(boot.target_progress, step_lerp)
        .max(boot.displayed_progress);

    // Adaptive Estimated Time Remaining (ETA) from true wall-clock completion velocity
    let dp = (boot.displayed_progress - boot.prev_progress_sample).max(0.0);
    boot.prev_progress_sample = boot.displayed_progress;
    if dp > 0.0002 {
        let inst_rate = (dp / real_dt).clamp(0.015, 2.50);
        boot.smoothed_rate = boot.smoothed_rate * 0.72 + inst_rate * 0.28;
    } else {
        boot.smoothed_rate = (boot.smoothed_rate * (1.0 - (real_dt * 0.35).min(0.25))).max(0.015);
    }

    let avg_rate = (boot.displayed_progress / boot.elapsed_secs.max(0.08)).clamp(0.015, 2.50);
    let effective_rate = (boot.smoothed_rate * 0.55 + avg_rate * 0.45).max(0.015);
    let rem = (1.0 - boot.displayed_progress).max(0.0);
    let raw_eta = rem / effective_rate;
    let eta_blend = (real_dt * 5.5).clamp(0.12, 1.0);
    boot.smoothed_eta_secs = boot.smoothed_eta_secs.lerp(raw_eta, eta_blend);

    #[cfg(target_arch = "wasm32")]
    emit_wasm_telemetry(&boot);
}

fn advance_to_next_stage(boot: &mut BootState, next_idx: usize) {
    boot.stage_idx = next_idx;
    boot.stage_dispatched = false;
    boot.stage_elapsed = 0.0;
}

fn format_eta_fr(eta_secs: f32, ready: bool) -> String {
    if ready || eta_secs <= 0.05 {
        "0.0 s (Prêt)".into()
    } else if eta_secs < 0.30 {
        "< 0.3 s".into()
    } else {
        format!("~{eta_secs:.1} s")
    }
}

fn sync_native_loading_ui(
    boot: Option<Res<BootState>>,
    mut root_bg_q: Query<&mut BackgroundColor, (With<LoadingScreenRoot>, Without<LoadingCardPanel>, Without<LoadingProgressBarFill>)>,
    mut card_bg_q: Query<(&mut BackgroundColor, &mut BorderColor), (With<LoadingCardPanel>, Without<LoadingScreenRoot>, Without<LoadingProgressBarFill>)>,
    mut fill_q: Query<(&mut Node, &mut BackgroundColor), With<LoadingProgressBarFill>>,
    mut badge_q: Query<&mut Text, (With<LoadingPhaseBadgeText>, Without<LoadingPercentText>, Without<LoadingTimingText>, Without<LoadingActiveActionsText>)>,
    mut pct_q: Query<&mut Text, (With<LoadingPercentText>, Without<LoadingPhaseBadgeText>, Without<LoadingTimingText>, Without<LoadingActiveActionsText>)>,
    mut timing_q: Query<&mut Text, (With<LoadingTimingText>, Without<LoadingPhaseBadgeText>, Without<LoadingPercentText>, Without<LoadingActiveActionsText>)>,
    mut actions_q: Query<&mut Text, (With<LoadingActiveActionsText>, Without<LoadingPhaseBadgeText>, Without<LoadingPercentText>, Without<LoadingTimingText>)>,
    mut chk_badge_q: Query<(&LoadingCheckBadgeText, &mut Text, &mut TextColor), (Without<LoadingPhaseBadgeText>, Without<LoadingPercentText>, Without<LoadingTimingText>, Without<LoadingActiveActionsText>, Without<LoadingCheckLabelText>, Without<LoadingCheckDetailText>)>,
    mut chk_label_q: Query<(&LoadingCheckLabelText, &mut TextColor), (Without<LoadingCheckBadgeText>, Without<LoadingCheckDetailText>)>,
    mut chk_detail_q: Query<(&LoadingCheckDetailText, &mut Text, &mut TextColor), (Without<LoadingPhaseBadgeText>, Without<LoadingPercentText>, Without<LoadingTimingText>, Without<LoadingActiveActionsText>, Without<LoadingCheckBadgeText>, Without<LoadingCheckLabelText>)>,
) {
    let Some(boot) = boot else {
        return;
    };
    if boot.overlay_despawned {
        return;
    }

    let pct_num = (boot.displayed_progress * 100.0).round().clamp(0.0, 100.0);
    let shown_stage = (boot.stage_idx + 1).min(NUM_PRINCIPAL_CHECKS);

    for mut txt in &mut badge_q {
        txt.0 = if boot.ready {
            "PRÊT — 8 / 8".into()
        } else {
            format!("ÉTAPE {shown_stage} / {NUM_PRINCIPAL_CHECKS}")
        };
    }

    for mut txt in &mut pct_q {
        txt.0 = format!("Progression globale : {pct_num:.0} %");
    }

    for mut txt in &mut timing_q {
        txt.0 = format!(
            "Temps estimé : {}  |  Écoulé : {:.1} s",
            format_eta_fr(boot.smoothed_eta_secs, boot.ready),
            boot.elapsed_secs
        );
    }

    for (mut node, mut bg) in &mut fill_q {
        node.width = Val::Percent(pct_num);
        if boot.ready {
            bg.0 = Color::srgb(0.22, 0.88, 0.60);
        }
    }

    for mut txt in &mut actions_q {
        txt.0 = format!(
            "▸ {}\n▸ {}\n▸ {}",
            boot.active_actions[0], boot.active_actions[1], boot.active_actions[2]
        );
    }

    for (idx_comp, mut txt, mut col) in &mut chk_badge_q {
        let item = &boot.checks[idx_comp.0];
        txt.0 = item.status.badge_text().into();
        col.0 = item.status.badge_color();
    }

    for (idx_comp, mut col) in &mut chk_label_q {
        let item = &boot.checks[idx_comp.0];
        col.0 = match item.status {
            CheckStatus::Pending => Color::srgba(0.62, 0.72, 0.78, 0.72),
            CheckStatus::Active => Color::srgb(0.98, 0.94, 0.84),
            CheckStatus::Passed => Color::srgb(0.88, 0.95, 0.92),
            CheckStatus::Warning => Color::srgb(0.96, 0.78, 0.72),
        };
    }

    for (idx_comp, mut txt, mut col) in &mut chk_detail_q {
        let item = &boot.checks[idx_comp.0];
        txt.0 = item.detail.clone();
        col.0 = match item.status {
            CheckStatus::Pending => Color::srgba(0.46, 0.56, 0.64, 0.68),
            CheckStatus::Active => Color::srgb(0.95, 0.76, 0.34),
            CheckStatus::Passed => Color::srgb(0.28, 0.86, 0.62),
            CheckStatus::Warning => Color::srgb(0.94, 0.52, 0.40),
        };
    }

    // Smooth fade-out once ready so the live 3D ocean reveals cleanly underneath
    if boot.ready {
        let alpha = (1.0 - boot.fade_timer / 0.42).clamp(0.0, 1.0);
        for mut bg in &mut root_bg_q {
            bg.0 = Color::srgba(0.024, 0.047, 0.071, 0.98 * alpha);
        }
        for (mut bg, mut border) in &mut card_bg_q {
            bg.0 = Color::srgba(0.039, 0.078, 0.114, 0.96 * alpha);
            *border = BorderColor::all(Color::srgba(0.32, 0.62, 0.72, 0.34 * alpha));
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(target_arch = "wasm32")]
fn emit_wasm_telemetry(boot: &BootState) {
    let mut checks_json = String::with_capacity(1024);
    checks_json.push('[');
    for (i, c) in boot.checks.iter().enumerate() {
        if i > 0 {
            checks_json.push(',');
        }
        checks_json.push_str(&format!(
            "{{\"id\":\"{}\",\"label\":\"{}\",\"status\":\"{}\",\"detail\":\"{}\"}}",
            c.id,
            escape_json(c.label),
            c.status.as_str(),
            escape_json(&c.detail)
        ));
    }
    checks_json.push(']');

    let payload = format!(
        "{{\"engineProgress\":{:.4},\"etaSecs\":{:.3},\"elapsedSecs\":{:.3},\"ready\":{},\"stageIdx\":{},\"totalStages\":{},\"activeActions\":[\"{}\",\"{}\",\"{}\"],\"checks\":{}}}",
        boot.displayed_progress,
        boot.smoothed_eta_secs,
        boot.elapsed_secs,
        boot.ready,
        boot.stage_idx.min(NUM_PRINCIPAL_CHECKS),
        NUM_PRINCIPAL_CHECKS,
        escape_json(&boot.active_actions[0]),
        escape_json(&boot.active_actions[1]),
        escape_json(&boot.active_actions[2]),
        checks_json
    );
    push_boot_telemetry_to_dom(&payload);
}

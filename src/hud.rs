use bevy::prelude::*;

use crate::{
    entities::{AbyssalLeviathan, FishSchoolsState},
    player::{CameraViewMode, MarineCameraRig, SailorController, SailorSurface},
    procedural_meshes::ExternalPropsLoaded,
    ship::{ExploitationLedger, ShipState},
    wave_field::{ABYSS_TRENCH_CENTER, OceanWeather, PIER_END, seabed_height},
};

#[derive(Component)]
pub struct MarineHudRoot;

#[derive(Component)]
pub struct TelemetryText;

#[derive(Component)]
pub struct ControlsHelpPanel;

#[derive(Component)]
pub struct StatusBannerText;

#[derive(Component)]
pub enum SonarBlipKind {
    Fish(usize),
    IslandPier,
    AbyssZone,
    Leviathan,
}

pub struct MarineHudPlugin;

impl Plugin for MarineHudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_marine_hud_and_sonar.run_if(crate::loading::is_game_ready),
        );
    }
}

const SONAR_SIZE_PX: f32 = 136.0;
const SONAR_RANGE_M: f32 = 210.0;

pub(crate) fn spawn_marine_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let ui_font: Handle<Font> = asset_server.load("fonts/DejaVuSans.ttf");
    let make_font = |sz: f32| TextFont {
        font: ui_font.clone().into(),
        font_size: bevy::text::FontSize::Px(sz),
        ..default()
    };

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            Visibility::Hidden,
            MarineHudRoot,
        ))
        .with_children(|root| {
            // Left column: Sleek Compact Navigation & Exploitation Telemetry
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(8.0)),
                    row_gap: Val::Px(3.0),
                    max_width: Val::Px(285.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.06, 0.09, 0.68)),
                BorderColor::all(Color::srgba(0.24, 0.48, 0.56, 0.52)),
            ))
            .with_children(|panel| {
                panel.spawn((
                    Text::new("NAUTILUS IV — INSTRUMENTATION"),
                    make_font(11.5),
                    TextColor(Color::srgb(0.46, 0.86, 0.92)),
                ));
                panel.spawn((
                    Text::new(""),
                    make_font(11.0),
                    TextColor(Color::srgb(0.88, 0.92, 0.95)),
                    TelemetryText,
                ));
            });

            // Center-Bottom Status / Alert Banner
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(14.0),
                left: Val::Percent(22.0),
                width: Val::Percent(56.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|banner_wrap| {
                banner_wrap.spawn((
                    Text::new("Nautilus IV prêt — [Z/S] Moteur | [Q/D] Barre | [V/F10] Vue 1P/3P | [F9/H] Aide"),
                    make_font(12.5),
                    TextColor(Color::srgb(0.96, 0.88, 0.58)),
                    StatusBannerText,
                ));
            });

            // Right column: Compact Help Badge/Panel (top) + Live Bathymetric Sonar Scope (bottom)
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                height: Val::Percent(100.0),
                ..default()
            })
            .with_children(|right_col| {
                // Compact Top-Right Badge + Toggleable Full Controls Overlay (collapsed by default so screen stays clean!)
                right_col
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|top_r| {
                        top_r.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.03, 0.06, 0.09, 0.68)),
                            BorderColor::all(Color::srgba(0.24, 0.48, 0.56, 0.48)),
                        ))
                        .with_children(|badge| {
                            badge.spawn((
                                Text::new("[H / F9] Commandes  |  [V / F10] Caméra 1P/3P"),
                                make_font(10.5),
                                TextColor(Color::srgb(0.76, 0.88, 0.92)),
                            ));
                        });

                        top_r
                            .spawn((
                                Node {
                                    padding: UiRect::all(Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.03, 0.06, 0.09, 0.84)),
                                BorderColor::all(Color::srgba(0.22, 0.42, 0.50, 0.55)),
                                Visibility::Hidden,
                                ControlsHelpPanel,
                            ))
                            .with_children(|help| {
                                help.spawn((
                                    Text::new(
                                        "COMMANDES COMPLÈTES\n\
                                         [Z/S] ou [Haut/Bas] : Moteur / Marche\n\
                                         [Q/D] ou [Gauche/Droite] : Barre / Tourner\n\
                                         [Espace] : Stop machines | [Clic+Souris/Molette] : Caméra\n\
                                         [V], [C] ou [F10] : Vue 1ère / 3ème Personne\n\
                                         [E] : Lâcher / Prendre la barre (marcher sur pont)\n\
                                         [B] : Débarquer / Embarquer (Île du Phare)\n\
                                         [F] : Treuil abyssal | [T] : Chalut de pêche\n\
                                         [L] : Projecteur | [R] : Sonar | [G] : Corne de brume\n\
                                         [U] : Vendre & Réparer (ponton) | [K] : Test Choc Ragdoll\n\
                                         [F1..F4] : Météo | [F7] : Émergence Léviathan | [F8] : Props CC0",
                                    ),
                                    make_font(10.5),
                                    TextColor(Color::srgb(0.82, 0.88, 0.92)),
                                ));
                            });
                    });

                // Bathymetric Sonar Scope
                right_col
                    .spawn((
                        Node {
                            width: Val::Px(SONAR_SIZE_PX),
                            height: Val::Px(SONAR_SIZE_PX),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.01, 0.07, 0.06, 0.84)),
                        BorderColor::all(Color::srgba(0.18, 0.72, 0.58, 0.75)),
                    ))
                    .with_children(|sonar| {
                        sonar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                top: Val::Px(3.0),
                                left: Val::Px(5.0),
                                ..default()
                            },
                            Text::new("SONAR 210m"),
                            make_font(10.0),
                            TextColor(Color::srgba(0.32, 0.92, 0.72, 0.88)),
                        ));

                        let half = SONAR_SIZE_PX * 0.5;
                        sonar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(half - 3.0),
                                top: Val::Px(half - 3.0),
                                width: Val::Px(6.0),
                                height: Val::Px(6.0),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));

                        for idx in 0..4 {
                            sonar.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(5.0),
                                    height: Val::Px(5.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.22, 0.95, 0.45)),
                                SonarBlipKind::Fish(idx),
                            ));
                        }

                        sonar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(7.0),
                                height: Val::Px(7.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.78, 0.22)),
                            SonarBlipKind::IslandPier,
                        ));

                        sonar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(7.0),
                                height: Val::Px(7.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.20, 0.78, 1.0)),
                            SonarBlipKind::AbyssZone,
                        ));

                        sonar.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(8.0),
                                height: Val::Px(8.0),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.18, 0.20)),
                            SonarBlipKind::Leviathan,
                        ));
                    });
            });
        });
}

fn update_marine_hud_and_sonar(
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<OceanWeather>,
    ledger: Res<ExploitationLedger>,
    ext_props: Res<ExternalPropsLoaded>,
    schools: Res<FishSchoolsState>,
    ship_q: Query<(&Transform, &ShipState)>,
    sailor_q: Query<&SailorController>,
    cam_q: Query<&MarineCameraRig>,
    lev_q: Query<&AbyssalLeviathan>,
    mut help_vis_q: Query<&mut Visibility, With<ControlsHelpPanel>>,
    mut telemetry_q: Query<&mut Text, (With<TelemetryText>, Without<StatusBannerText>)>,
    mut banner_q: Query<(&mut Text, &mut TextColor), (With<StatusBannerText>, Without<TelemetryText>)>,
    mut blips_q: Query<(&SonarBlipKind, &mut Node, &mut BackgroundColor)>,
) {
    if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::F9) {
        for mut vis in &mut help_vis_q {
            *vis = match *vis {
                Visibility::Hidden => Visibility::Inherited,
                _ => Visibility::Hidden,
            };
        }
    }

    let Some((ship_tf, ship)) = ship_q.iter().next() else {
        return;
    };

    let speed_kts = ship.linear_velocity.length() * 1.94384;
    let bed_y = seabed_height(ship_tf.translation.x, ship_tf.translation.z);
    let depth_under_keel = (-bed_y - 1.5).max(0.0);

    let ship_up = ship_tf.up().as_vec3();
    let heel_deg = ship_up.dot(ship_tf.right().as_vec3()).asin().to_degrees();
    let pitch_deg = ship_up.dot(ship_tf.forward().as_vec3()).asin().to_degrees();

    let cam_label = cam_q
        .iter()
        .next()
        .map(|c| match c.mode {
            CameraViewMode::FirstPerson => "1ère Personne",
            CameraViewMode::ThirdPerson => "3ème Personne",
        })
        .unwrap_or("3ème Personne");

    let pos_label = sailor_q
        .iter()
        .next()
        .map(|s| match (s.surface, s.steering_helm) {
            (SailorSurface::OnShipDeck, true) => "Poste de Barre",
            (SailorSurface::OnShipDeck, false) => "Pont Libre",
            (SailorSurface::OnIslandLand, _) => "Île du Phare",
        })
        .unwrap_or("Pont");

    if let Some(mut txt) = telemetry_q.iter_mut().next() {
        txt.0 = format!(
            "{} | Vue {}\n\
             Moteur {:+.0}% | Barre {:+.0}° | {:.1} nds\n\
             Roulis {:+.1}° | Tangage {:+.1}° | Coque {:.0}%\n\
             {}\n\
             Vent {:.0} nds | Fond {:.1} m\n\
             Treuil {:.1} m {} | Chalut {}\n\
             Pêche {:.1} kg | Spécimens {} | {} cr.{}",
            pos_label,
            cam_label,
            ship.throttle * 100.0,
            ship.rudder * 35.0,
            speed_kts,
            heel_deg,
            pitch_deg,
            ship.hull_integrity,
            weather.regime.label_fr(),
            weather.wind_speed_knots * weather.gust_factor,
            depth_under_keel,
            ship.winch_depth,
            if ship.winch_has_sample { "[PLEIN]" } else { "" },
            if ship.trawl_deployed { "ACTIF" } else { "Relevé" },
            ledger.fish_caught_kg,
            ledger.abyssal_specimens,
            ledger.credits,
            if ext_props.0 { "\n[Props 3D CC0 : ACTIFS]" } else { "" },
        );
    }

    if let Some((mut b_txt, mut b_col)) = banner_q.iter_mut().next() {
        if ledger.status_timer > 0.01 && !ledger.status_message.is_empty() {
            b_txt.0 = ledger.status_message.clone();
            let alpha = (ledger.status_timer / 1.2).clamp(0.0, 1.0);
            b_col.0 = Color::srgba(0.98, 0.88, 0.52, alpha);
        } else {
            b_txt.0.clear();
        }
    }

    let ship_xz = Vec2::new(ship_tf.translation.x, ship_tf.translation.z);
    let fwd3 = ship_tf.forward().as_vec3();
    let fwd = Vec2::new(fwd3.x, fwd3.z).normalize_or_zero();
    let right = Vec2::new(-fwd.y, fwd.x);

    let lev_xz = lev_q
        .iter()
        .next()
        .map(|l| Vec2::new(l.head_pos.x, l.head_pos.z))
        .unwrap_or(Vec2::splat(-999.0));

    let half = SONAR_SIZE_PX * 0.5;
    let max_px = half - 9.0;

    let project_to_sonar = |world_xz: Vec2| -> (f32, f32, f32) {
        let rel = world_xz - ship_xz;
        let sx = rel.dot(right) / SONAR_RANGE_M;
        let sy = -rel.dot(fwd) / SONAR_RANGE_M;
        let v = Vec2::new(sx, sy);
        let clamped = if v.length() > 1.0 { v.normalize() } else { v };
        (
            half + clamped.x * max_px,
            half + clamped.y * max_px,
            rel.length(),
        )
    };

    let pulse = (weather.time * 5.5).sin() * 0.5 + 0.5;

    for (kind, mut node, mut bg) in &mut blips_q {
        match *kind {
            SonarBlipKind::Fish(i) => {
                let c = schools.centers[i];
                let (px, py, _d) = project_to_sonar(Vec2::new(c.x, c.z));
                node.left = Val::Px(px - 2.5);
                node.top = Val::Px(py - 2.5);
            }
            SonarBlipKind::IslandPier => {
                let (px, py, _d) = project_to_sonar(PIER_END);
                node.left = Val::Px(px - 3.5);
                node.top = Val::Px(py - 3.5);
            }
            SonarBlipKind::AbyssZone => {
                let (px, py, _d) = project_to_sonar(ABYSS_TRENCH_CENTER);
                node.left = Val::Px(px - 3.5);
                node.top = Val::Px(py - 3.5);
            }
            SonarBlipKind::Leviathan => {
                let (px, py, d) = project_to_sonar(lev_xz);
                node.left = Val::Px(px - 4.0);
                node.top = Val::Px(py - 4.0);
                let alert_alpha = if d < 65.0 {
                    0.55 + pulse * 0.45
                } else {
                    0.35 + pulse * 0.25
                };
                bg.0 = Color::srgba(1.0, 0.16, 0.18, alert_alpha);
            }
        }
    }
}

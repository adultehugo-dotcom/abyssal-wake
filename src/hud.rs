use bevy::prelude::*;

use crate::{
    entities::{AbyssalLeviathan, FishSchoolsState, MaritimeHorrorDirector},
    player::{CameraViewMode, MarineCameraRig, SailorController, SailorSurface},
    procedural_meshes::ExternalPropsLoaded,
    ship::{ExploitationLedger, ShipState},
    wave_field::{ABYSS_TRENCH_CENTER, OceanWeather, PIER_END, seabed_height},
};

#[derive(Component)]
pub struct MarineHudRoot;

#[derive(Component)]
pub struct MetalInstrumentPanel;

#[derive(Component)]
pub struct TelemetryText;

#[derive(Component)]
pub struct ContractsText;

#[derive(Component)]
pub struct CompassBearingText;

#[derive(Component)]
pub struct AnomalyWarningText;

#[derive(Component)]
pub struct ControlsHelpPanel;

#[derive(Component)]
pub struct StatusBannerText;

#[derive(Component)]
pub struct SonarScopeBox;

#[derive(Component)]
pub struct SonarSweepArm;

#[derive(Component)]
pub enum SonarBlipKind {
    Fish(usize),
    IslandPier,
    AbyssZone,
    Leviathan,
    GhostAnomaly,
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

const SONAR_SIZE_PX: f32 = 204.0;
const SONAR_RANGE_M: f32 = 225.0;

pub(crate) fn spawn_marine_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let ui_font: Handle<Font> = asset_server.load("fonts/DejaVuSans.ttf");
    let make_font = |sz: f32| TextFont {
        font: ui_font.clone().into(),
        font_size: bevy::text::FontSize::Px(sz),
        ..default()
    };

    let plate_bg = Color::srgba(0.042, 0.054, 0.064, 0.90);
    let rust_border = Color::srgba(0.52, 0.34, 0.20, 0.76);
    let sodium_amber = Color::srgb(0.93, 0.69, 0.34);
    let phosphor_green = Color::srgb(0.32, 0.90, 0.62);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
            Visibility::Hidden,
            MarineHudRoot,
        ))
        .with_children(|root| {
            // ================= LEFT COLUMN: RIVETED IRON INSTRUMENTATION & CONTRACTS =================
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_self: AlignSelf::FlexStart,
                row_gap: Val::Px(10.0),
                width: Val::Px(348.0),
                ..default()
            })
            .with_children(|left_col| {
                // 1. Bridge Telemetry Plate
                left_col
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(12.0)),
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(plate_bg),
                        BorderColor::all(rust_border),
                        MetalInstrumentPanel,
                    ))
                    .with_children(|panel| {
                        panel.spawn((
                            Text::new("[+ NAUTILUS IV // PASSERELLE ACIER +]"),
                            make_font(13.0),
                            TextColor(sodium_amber),
                        ));
                        panel.spawn((
                            Text::new(""),
                            make_font(13.2),
                            TextColor(Color::srgb(0.87, 0.90, 0.88)),
                            TelemetryText,
                        ));
                    });

                // 2. Abyssal Expedition Contracts Plate
                left_col
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            padding: UiRect::all(Val::Px(12.0)),
                            row_gap: Val::Px(5.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.036, 0.046, 0.054, 0.88)),
                        BorderColor::all(Color::srgba(0.42, 0.30, 0.20, 0.72)),
                        MetalInstrumentPanel,
                    ))
                    .with_children(|cpanel| {
                        cpanel.spawn((
                            Text::new("[+ JOURNAL DES CONTRATS ABYSSAUX +]"),
                            make_font(12.5),
                            TextColor(phosphor_green),
                        ));
                        cpanel.spawn((
                            Text::new(""),
                            make_font(12.6),
                            TextColor(Color::srgb(0.84, 0.88, 0.86)),
                            ContractsText,
                        ));
                    });
            });

            // ================= TOP-CENTER: MAGNETIC COMPASS & HORROR ANOMALY STRIP =================
            root.spawn(Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(27.0),
                width: Val::Percent(46.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|top_mid| {
                top_mid
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(plate_bg),
                        BorderColor::all(rust_border),
                        MetalInstrumentPanel,
                    ))
                    .with_children(|comp| {
                        comp.spawn((
                            Text::new("CAP 000° N  |  PHARE 170m  •  BANCS 60m  •  FOSSE 285m"),
                            make_font(13.2),
                            TextColor(Color::srgb(0.90, 0.86, 0.74)),
                            CompassBearingText,
                        ));
                    });

                top_mid.spawn((
                    Text::new(""),
                    make_font(13.5),
                    TextColor(Color::srgba(0.96, 0.26, 0.22, 0.0)),
                    AnomalyWarningText,
                ));
            });

            // ================= BOTTOM-CENTER: CONTEXTUAL ACTION / ALERT BANNER =================
            root.spawn(Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(18.0),
                left: Val::Percent(20.0),
                width: Val::Percent(60.0),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|banner_wrap| {
                banner_wrap
                    .spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(4.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.035, 0.045, 0.055, 0.86)),
                        BorderColor::all(Color::srgba(0.52, 0.35, 0.20, 0.65)),
                    ))
                    .with_children(|b_box| {
                        b_box.spawn((
                            Text::new(
                                "Nautilus IV prêt — [Z/S] Moteur | [Q/D] Barre | [V] Vue Timonerie 1P/3P | [P] Heure | [H] Aide",
                            ),
                            make_font(13.8),
                            TextColor(Color::srgb(0.96, 0.80, 0.46)),
                            StatusBannerText,
                        ));
                    });
            });

            // ================= RIGHT COLUMN: HELP TOGGLE & CRT BATHYMETRIC SONAR (204x204) =================
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                height: Val::Percent(100.0),
                ..default()
            })
            .with_children(|right_col| {
                // Top-Right Controls Badge + Collapsible Full Manual
                right_col
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexEnd,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|top_r| {
                        top_r
                            .spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(plate_bg),
                                BorderColor::all(rust_border),
                            ))
                            .with_children(|badge| {
                                badge.spawn((
                                    Text::new("[H] Commandes  |  [V] Caméra 1P/3P  |  [P] Cycle Jour/Nuit"),
                                    make_font(12.5),
                                    TextColor(Color::srgb(0.86, 0.84, 0.76)),
                                ));
                            });

                        top_r
                            .spawn((
                                Node {
                                    padding: UiRect::all(Val::Px(12.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    border_radius: BorderRadius::all(Val::Px(4.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.032, 0.042, 0.050, 0.94)),
                                BorderColor::all(rust_border),
                                Visibility::Hidden,
                                ControlsHelpPanel,
                            ))
                            .with_children(|help| {
                                help.spawn((
                                    Text::new(
                                        "MANUEL DE PASSERELLE — NAUTILUS IV\n\
                                         [Z / S] ou [Haut / Bas] : Régime Moteur / Marche\n\
                                         [Q / D] ou [Gauche / Droite] : Gouvernail / Tourner\n\
                                         [Espace] : Stop machines d'urgence\n\
                                         [Clic + Souris / Molette] : Orienter & Zoomer Caméra\n\
                                         [V] ou [C] : Vue 1ère Personne (Timonerie) <-> 3ème Personne\n\
                                         [E] : Lâcher / Reprendre la barre (marcher sur le pont)\n\
                                         [B] : Débarquer / Remonter (Ponton de l'Île du Phare)\n\
                                         [T] : Déployer / Relever le Chalut pélagique\n\
                                         [F] (et [X]) : Descendre / Remonter le Treuil abyssal (-125 m)\n\
                                         [U] : Livrer la pêche & Ressouder la coque (au Ponton)\n\
                                         [L] (et [ / ]) : Projecteur de proue | [R] : Ping Sonar\n\
                                         [G] : Corne de brume (repousse le Léviathan !)\n\
                                         [P] / [O] : Avancer / Figer l'heure (Crépuscule / Nuit / Jour)\n\
                                         [F1..F4] : Météo | [F7] : Émergence Léviathan | [F8] : Props 3D",
                                    ),
                                    make_font(12.2),
                                    TextColor(Color::srgb(0.86, 0.90, 0.88)),
                                ));
                            });
                    });

                // Bottom-Right Rusted CRT Bathymetric Sonar Scope + Legend
                right_col
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            padding: UiRect::all(Val::Px(8.0)),
                            row_gap: Val::Px(6.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(plate_bg),
                        BorderColor::all(rust_border),
                        MetalInstrumentPanel,
                    ))
                    .with_children(|bezel| {
                        bezel.spawn((
                            Text::new("[+ ÉCHOSONDEUR CRT — PORTÉE 225m +]"),
                            make_font(11.5),
                            TextColor(phosphor_green),
                        ));

                        bezel
                            .spawn((
                                Node {
                                    width: Val::Px(SONAR_SIZE_PX),
                                    height: Val::Px(SONAR_SIZE_PX),
                                    border: UiRect::all(Val::Px(2.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.010, 0.052, 0.040, 0.94)),
                                BorderColor::all(Color::srgba(0.22, 0.72, 0.52, 0.78)),
                                SonarScopeBox,
                            ))
                            .with_children(|sonar| {
                                let half = SONAR_SIZE_PX * 0.5;

                                // CRT Crosshair horizontal & vertical hairlines
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.0),
                                        top: Val::Px(half - 0.5),
                                        width: Val::Px(SONAR_SIZE_PX),
                                        height: Val::Px(1.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.20, 0.65, 0.45, 0.26)),
                                ));
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(half - 0.5),
                                        top: Val::Px(0.0),
                                        width: Val::Px(1.0),
                                        height: Val::Px(SONAR_SIZE_PX),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.20, 0.65, 0.45, 0.26)),
                                ));

                                // Rotating sweep indicator dot orbiting the CRT scope
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(half),
                                        top: Val::Px(half),
                                        width: Val::Px(5.0),
                                        height: Val::Px(5.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.38, 0.98, 0.72, 0.55)),
                                    SonarSweepArm,
                                ));

                                // Center Ship Icon
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(half - 3.5),
                                        top: Val::Px(half - 3.5),
                                        width: Val::Px(7.0),
                                        height: Val::Px(7.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.96, 0.94, 0.86)),
                                ));

                                // 4 Fish School Blips
                                for idx in 0..4 {
                                    sonar.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            width: Val::Px(6.5),
                                            height: Val::Px(6.5),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.24, 0.96, 0.50)),
                                        SonarBlipKind::Fish(idx),
                                    ));
                                }

                                // Island Pier Blip
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(8.5),
                                        height: Val::Px(8.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1.0, 0.76, 0.24)),
                                    SonarBlipKind::IslandPier,
                                ));

                                // Abyssal Trench Blip
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(8.5),
                                        height: Val::Px(8.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.22, 0.80, 1.0)),
                                    SonarBlipKind::AbyssZone,
                                ));

                                // Leviathan Critical Threat Blip
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(10.0),
                                        height: Val::Px(10.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1.0, 0.16, 0.18)),
                                    SonarBlipKind::Leviathan,
                                ));

                                // Phantom Horror Ghost Blip
                                sonar.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-40.0),
                                        top: Val::Px(-40.0),
                                        width: Val::Px(7.5),
                                        height: Val::Px(7.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.75, 1.0, 0.88, 0.0)),
                                    SonarBlipKind::GhostAnomaly,
                                ));
                            });

                        bezel.spawn((
                            Text::new("VERT: Bancs  |  AMBRE: Ponton  |  BLEU: Fosse  |  ROUGE: Menace"),
                            make_font(10.5),
                            TextColor(Color::srgb(0.68, 0.76, 0.72)),
                        ));
                    });
            });
        });
}

fn cardinal_fr(deg: f32) -> &'static str {
    let norm = deg.rem_euclid(360.0);
    if !(22.5..337.5).contains(&norm) {
        "N"
    } else if norm < 67.5 {
        "NE"
    } else if norm < 112.5 {
        "E"
    } else if norm < 157.5 {
        "SE"
    } else if norm < 202.5 {
        "S"
    } else if norm < 247.5 {
        "SO"
    } else if norm < 292.5 {
        "O"
    } else {
        "NO"
    }
}

fn relative_sector_arrow(fwd: Vec2, right: Vec2, rel: Vec2) -> &'static str {
    let d = rel.normalize_or_zero();
    let f = d.dot(fwd);
    let r = d.dot(right);
    if f > 0.55 {
        "▲"
    } else if f < -0.55 {
        "▼"
    } else if r > 0.0 {
        "►"
    } else {
        "◄"
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_marine_hud_and_sonar(
    keys: Res<ButtonInput<KeyCode>>,
    weather: Res<OceanWeather>,
    ledger: Res<ExploitationLedger>,
    horror: Res<MaritimeHorrorDirector>,
    ext_props: Res<ExternalPropsLoaded>,
    schools: Res<FishSchoolsState>,
    ship_q: Query<(&Transform, &ShipState)>,
    sailor_q: Query<&SailorController>,
    cam_q: Query<&MarineCameraRig>,
    lev_q: Query<&AbyssalLeviathan>,
    mut help_vis_q: Query<&mut Visibility, With<ControlsHelpPanel>>,
    mut panels_q: Query<&mut BorderColor, (With<MetalInstrumentPanel>, Without<SonarScopeBox>)>,
    mut sonar_box_q: Query<(&mut BackgroundColor, &mut BorderColor), With<SonarScopeBox>>,
    mut sweep_q: Query<&mut Node, (With<SonarSweepArm>, Without<SonarBlipKind>)>,
    mut text_set: ParamSet<(
        Query<&mut Text, With<TelemetryText>>,
        Query<&mut Text, With<ContractsText>>,
        Query<&mut Text, With<CompassBearingText>>,
        Query<(&mut Text, &mut TextColor), With<AnomalyWarningText>>,
        Query<(&mut Text, &mut TextColor), With<StatusBannerText>>,
    )>,
    mut blips_q: Query<(&SonarBlipKind, &mut Node, &mut BackgroundColor), Without<SonarScopeBox>>,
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
            CameraViewMode::FirstPerson => "1P Timonerie",
            CameraViewMode::ThirdPerson => "3P Extérieur",
        })
        .unwrap_or("3P Extérieur");

    let pos_label = sailor_q
        .iter()
        .next()
        .map(|s| match (s.surface, s.steering_helm) {
            (SailorSurface::OnShipDeck, true) => "À la Barre",
            (SailorSurface::OnShipDeck, false) => "Pont Libre",
            (SailorSurface::OnIslandLand, _) => "Île du Phare",
        })
        .unwrap_or("Pont");

    let voltage = 24.2 * weather.power_blackout_factor;
    let volt_tag = if weather.power_blackout_factor < 0.75 {
        " [CHUTE !]"
    } else {
        ""
    };

    if let Some(mut txt) = text_set.p0().iter_mut().next() {
        txt.0 = format!(
            "{}  •  {}  •  {}\n\
             Moteur {:+.0} %  |  Barre {:+.0}°  |  Vitesse {:.1} nds\n\
             Coque {:.0} %  |  Roulis {:+.1}°  |  Tangage {:+.1}°\n\
             Fond {:.1} m  |  Vent {:.0} nds ({})\n\
             Treuil {:.1} m {}  |  Chalut {}\n\
             Génératrice {:.1} V{}{}",
            pos_label,
            cam_label,
            weather.time_of_day_label_fr(),
            ship.throttle * 100.0,
            ship.rudder * 35.0,
            speed_kts,
            ship.hull_integrity,
            heel_deg,
            pitch_deg,
            depth_under_keel,
            weather.wind_speed_knots * weather.gust_factor,
            weather.regime.label_fr(),
            ship.winch_depth,
            if ship.winch_has_sample { "[PLEIN]" } else { "" },
            if ship.trawl_deployed { "ACTIF" } else { "Relevé" },
            voltage,
            volt_tag,
            if !ext_props.0 { "  |  Props CC0: OFF" } else { "" },
        );
    }

    // 2. Expedition Contracts Journal
    let c1_done = ledger.contract_stage >= 1;
    let c2_done = ledger.contract_stage >= 2;
    let c3_done = ledger.contract_stage >= 3;
    let mark = |done: bool, active: bool| -> &'static str {
        if done {
            "[✓]"
        } else if active {
            "[▸]"
        } else {
            "[·]"
        }
    };

    if let Some(mut ctxt) = text_set.p1().iter_mut().next() {
        ctxt.0 = format!(
            "{} I. Chaluter 35 kg de poisson [T] ({:.0}/35 kg)\n\
             {} II. Prélever spécimen Fosse >75 m [F] (Max {:.0} m)\n\
             {} III. Livrer & souder au Ponton Phare [U]\n\
             ────────────────────────────────────\n\
             Cale : {:.1} kg  |  Spécimens : {}  |  {} cr.",
            mark(c1_done, ledger.contract_stage == 0),
            ledger.total_fish_caught_ever_kg.min(35.0),
            mark(c2_done, ledger.contract_stage == 1),
            ledger.max_winch_depth_reached,
            mark(c3_done, ledger.contract_stage == 2),
            ledger.fish_caught_kg,
            ledger.abyssal_specimens,
            ledger.credits,
        );
    }

    // 3. Magnetic Compass & Key Waypoint Bearings
    let ship_xz = Vec2::new(ship_tf.translation.x, ship_tf.translation.z);
    let fwd3 = ship_tf.forward().as_vec3();
    let fwd = Vec2::new(fwd3.x, fwd3.z).normalize_or_zero();
    let right = Vec2::new(-fwd.y, fwd.x);

    // Heading degrees (0° = North `-Z`, 90° = East `+X`)
    let heading_deg = fwd.x.atan2(-fwd.y).to_degrees().rem_euclid(360.0);

    let pier_rel = PIER_END - ship_xz;
    let pier_dist = pier_rel.length();
    let pier_arr = relative_sector_arrow(fwd, right, pier_rel);

    let mut nearest_fish_dist = f32::MAX;
    let mut nearest_fish_rel = Vec2::ZERO;
    for c in &schools.centers {
        let rel = Vec2::new(c.x, c.z) - ship_xz;
        let d = rel.length();
        if d < nearest_fish_dist {
            nearest_fish_dist = d;
            nearest_fish_rel = rel;
        }
    }
    let fish_arr = relative_sector_arrow(fwd, right, nearest_fish_rel);

    let abyss_rel = ABYSS_TRENCH_CENTER - ship_xz;
    let abyss_dist = abyss_rel.length();
    let abyss_arr = relative_sector_arrow(fwd, right, abyss_rel);

    if let Some(mut comp_txt) = text_set.p2().iter_mut().next() {
        comp_txt.0 = format!(
            "CAP {:03.0}° {:2}   |   {} PONTON {:.0}m   •   {} BANCS {:.0}m   •   {} FOSSE {:.0}m",
            heading_deg,
            cardinal_fr(heading_deg),
            pier_arr,
            pier_dist,
            fish_arr,
            nearest_fish_dist,
            abyss_arr,
            abyss_dist,
        );
    }

    // 4. Eerie Horror / Anomaly Warning Strip & Rust-Frame Alarm Pulse
    let pulse = (weather.time * 6.5).sin() * 0.5 + 0.5;
    let anom = weather.anomaly_interference;
    if let Some((mut atxt, mut acol)) = text_set.p3().iter_mut().next() {
        if !horror.active_alert_label.is_empty() || anom > 0.28 {
            atxt.0 = if !horror.active_alert_label.is_empty() {
                format!("⚠ {} ⚠", horror.active_alert_label)
            } else {
                "⚠ INTERFÉRENCE HYDROPHONE — PRÉSENCE ABYSSALE PROCHE ⚠".into()
            };
            acol.0 = Color::srgba(0.98, 0.28, 0.22, 0.55 + pulse * 0.45);
        } else {
            atxt.0.clear();
            acol.0 = Color::srgba(0.98, 0.28, 0.22, 0.0);
        }
    }

    let border_col = if anom > 0.35 || weather.power_blackout_factor < 0.7 {
        Color::srgba(0.82, 0.24, 0.18, 0.65 + pulse * 0.30)
    } else {
        Color::srgba(0.52, 0.34, 0.20, 0.76)
    };
    for mut bc in &mut panels_q {
        *bc = BorderColor::all(border_col);
    }

    // 5. Contextual Bottom Status / Interaction Prompt
    if let Some((mut b_txt, mut b_col)) = text_set.p4().iter_mut().next() {
        if ledger.status_timer > 0.01 && !ledger.status_message.is_empty() {
            b_txt.0 = ledger.status_message.clone();
            let alpha = (ledger.status_timer / 1.1).clamp(0.2, 1.0);
            b_col.0 = Color::srgba(0.98, 0.82, 0.46, alpha);
        } else if pier_dist < 25.0 {
            b_txt.0 = "Ponton du Phare à portée — [U] Vendre la pêche & Souder la coque  |  [B] Débarquer sur l'île".into();
            b_col.0 = Color::srgb(0.46, 0.94, 0.68);
        } else if abyss_dist < 140.0 {
            b_txt.0 = "Fosse Abyssale (-125 m) — [F] Descendre le treuil de prélèvement  |  [G] Corne de brume si menace".into();
            b_col.0 = Color::srgb(0.48, 0.84, 0.98);
        } else if nearest_fish_dist < 32.0 && !ship.trawl_deployed {
            b_txt.0 = "Banc pélagique détecté sous la coque — Appuyez sur [T] pour déployer le chalut".into();
            b_col.0 = Color::srgb(0.52, 0.95, 0.62);
        } else {
            b_txt.0 = "Suivez les bouées ambre vers le Ponton (▲) ou les bouées rouges vers la Fosse  |  [Z/S] Moteur  [Q/D] Barre".into();
            b_col.0 = Color::srgba(0.84, 0.80, 0.70, 0.85);
        }
    }

    // 6. CRT Bathymetric Sonar Scope + Rotating Sweep + Horror Static Glitch
    let half = SONAR_SIZE_PX * 0.5;
    let max_px = half - 10.0;

    let sweep_ang = weather.time * 2.4;
    for mut snode in &mut sweep_q {
        let sr = max_px * 0.72;
        snode.left = Val::Px(half + sweep_ang.cos() * sr - 2.5);
        snode.top = Val::Px(half + sweep_ang.sin() * sr - 2.5);
    }

    for (mut sbg, mut sbc) in &mut sonar_box_q {
        if anom > 0.35 {
            let glitch = ((weather.time * 33.0).sin().abs()) * anom * 0.08;
            sbg.0 = Color::srgba(0.02 + glitch, 0.045, 0.038, 0.94);
            *sbc = BorderColor::all(Color::srgba(0.92, 0.28, 0.22, 0.65 + pulse * 0.35));
        } else {
            sbg.0 = Color::srgba(0.010, 0.052, 0.040, 0.94);
            *sbc = BorderColor::all(Color::srgba(0.22, 0.72, 0.52, 0.78));
        }
    }

    let lev_xz = lev_q
        .iter()
        .next()
        .map(|l| Vec2::new(l.head_pos.x, l.head_pos.z))
        .unwrap_or(Vec2::splat(-999.0));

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

    for (kind, mut node, mut bg) in &mut blips_q {
        match *kind {
            SonarBlipKind::Fish(i) => {
                let c = schools.centers[i];
                let (px, py, _d) = project_to_sonar(Vec2::new(c.x, c.z));
                node.left = Val::Px(px - 3.25);
                node.top = Val::Px(py - 3.25);
            }
            SonarBlipKind::IslandPier => {
                let (px, py, _d) = project_to_sonar(PIER_END);
                node.left = Val::Px(px - 4.25);
                node.top = Val::Px(py - 4.25);
            }
            SonarBlipKind::AbyssZone => {
                let (px, py, _d) = project_to_sonar(ABYSS_TRENCH_CENTER);
                node.left = Val::Px(px - 4.25);
                node.top = Val::Px(py - 4.25);
            }
            SonarBlipKind::Leviathan => {
                let (px, py, d) = project_to_sonar(lev_xz);
                // Add slight CRT jitter when Leviathan is perilously close!
                let jitter = if d < 55.0 {
                    (weather.time * 41.0).sin() * 2.0
                } else {
                    0.0
                };
                node.left = Val::Px(px - 5.0 + jitter);
                node.top = Val::Px(py - 5.0 - jitter);
                let alert_alpha = if d < 75.0 {
                    0.60 + pulse * 0.40
                } else {
                    0.35 + pulse * 0.25
                };
                bg.0 = Color::srgba(1.0, 0.16, 0.18, alert_alpha);
            }
            SonarBlipKind::GhostAnomaly => {
                if horror.ghost_blip_timer > 0.05 {
                    let (px, py, _d) = project_to_sonar(horror.ghost_blip_xz);
                    node.left = Val::Px(px - 3.75);
                    node.top = Val::Px(py - 3.75);
                    let flicker = ((weather.time * 27.0).sin() * 0.5 + 0.5) * 0.85;
                    bg.0 = Color::srgba(0.72, 1.0, 0.86, flicker);
                } else {
                    node.left = Val::Px(-40.0);
                    node.top = Val::Px(-40.0);
                    bg.0 = Color::srgba(0.72, 1.0, 0.86, 0.0);
                }
            }
        }
    }
}

use bevy::prelude::*;

/// Shared Gerstner wave component synchronized between CPU physics/buoyancy and GPU WESL ocean shader.
#[derive(Clone, Copy, Debug)]
pub struct GerstnerWave {
    pub dir: Vec2,
    pub amplitude: f32,
    pub wavelength: f32,
    pub steepness: f32,
    pub speed_scale: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeatherRegime {
    CalmFog,
    FreshSwell,
    ViolentStorm,
    AbyssalSquall,
}

impl WeatherRegime {
    pub fn label_fr(self) -> &'static str {
        match self {
            WeatherRegime::CalmFog => "Brume Rampante & Mer d'Huile",
            WeatherRegime::FreshSwell => "Houle Crépusculaire & Grains",
            WeatherRegime::ViolentStorm => "Tempête Océanique Violente",
            WeatherRegime::AbyssalSquall => "Grain Abyssal & Anomalie",
        }
    }
}

/// Global dynamic weather, day-night twilight cycle, horror interference & ocean spectrum resource.
#[derive(Resource, Clone, Debug)]
pub struct OceanWeather {
    pub time: f32,
    pub regime: WeatherRegime,
    pub auto_cycle: bool,
    pub regime_timer: f32,

    /// Continuous day-twilight-night cycle in `[0.0, 1.0)`.
    /// Starts at `0.0` = luminous golden/blue maritime twilight (`sun_elevation = +0.24`),
    /// `0.25` = deep starry abyssal night, `0.55` = misty dawn, `0.78` = pale northern daylight.
    pub day_cycle_phase: f32,
    pub day_cycle_paused: bool,
    pub sun_dir: Vec3,
    pub daylight_factor: f32,
    pub twilight_warmth: f32,

    // Smoothly interpolated physical parameters
    pub wind_dir: Vec2,
    pub wind_speed_knots: f32,
    pub gust_factor: f32,
    pub wave_scale: f32,
    pub choppiness: f32,
    pub fog_density: f32,
    pub rain_intensity: f32,
    pub cloud_darkness: f32,
    pub sun_elevation: f32,

    // Maritime horror / electromagnetic interference state
    pub anomaly_interference: f32,
    pub power_blackout_factor: f32, // 1.0 = normal power, 0.08..0.4 = brownout/blackout flicker
    pub creeping_fog_boost: f32,
    pub bioluminescence: f32,

    // Lightning state
    pub lightning_flash: f32,
    pub lightning_cooldown: f32,
    pub lightning_dir: Vec3,
    pub pending_thunder_delay: Option<f32>,

    // Local water displacement wave caused by massive emerging entities (e.g. Leviathan)
    pub disturbance_pos: Vec2,
    pub disturbance_strength: f32,

    pub waves: [GerstnerWave; 6],
}

impl Default for OceanWeather {
    fn default() -> Self {
        let base_dir = Vec2::new(0.82, 0.57).normalize();
        let init_sun = Vec3::new(-0.62, 0.25, -0.74).normalize();
        Self {
            time: 0.0,
            regime: WeatherRegime::FreshSwell,
            auto_cycle: true,
            regime_timer: 0.0,
            day_cycle_phase: 0.0, // Starts right in luminous Golden / Blue Maritime Twilight!
            day_cycle_paused: false,
            sun_dir: init_sun,
            daylight_factor: 0.64,
            twilight_warmth: 0.88,
            wind_dir: base_dir,
            wind_speed_knots: 18.0,
            gust_factor: 1.0,
            wave_scale: 0.96,
            choppiness: 1.02,
            fog_density: 0.0028,
            rain_intensity: 0.08,
            cloud_darkness: 0.26,
            sun_elevation: 0.25,
            anomaly_interference: 0.0,
            power_blackout_factor: 1.0,
            creeping_fog_boost: 0.0,
            bioluminescence: 0.18,
            lightning_flash: 0.0,
            lightning_cooldown: 11.0,
            lightning_dir: Vec3::new(-0.5, 0.8, -0.4).normalize(),
            pending_thunder_delay: None,
            disturbance_pos: Vec2::new(-180.0, -180.0),
            disturbance_strength: 0.0,
            waves: [
                GerstnerWave {
                    dir: Vec2::new(0.85, 0.52).normalize(),
                    amplitude: 0.88,
                    wavelength: 58.0,
                    steepness: 0.34,
                    speed_scale: 1.0,
                },
                GerstnerWave {
                    dir: Vec2::new(0.68, 0.73).normalize(),
                    amplitude: 0.56,
                    wavelength: 33.0,
                    steepness: 0.32,
                    speed_scale: 1.08,
                },
                GerstnerWave {
                    dir: Vec2::new(0.94, 0.34).normalize(),
                    amplitude: 0.34,
                    wavelength: 19.5,
                    steepness: 0.28,
                    speed_scale: 1.14,
                },
                GerstnerWave {
                    dir: Vec2::new(0.42, 0.91).normalize(),
                    amplitude: 0.22,
                    wavelength: 11.3,
                    steepness: 0.25,
                    speed_scale: 1.2,
                },
                GerstnerWave {
                    dir: Vec2::new(0.97, -0.22).normalize(),
                    amplitude: 0.13,
                    wavelength: 6.7,
                    steepness: 0.22,
                    speed_scale: 1.32,
                },
                GerstnerWave {
                    dir: Vec2::new(0.25, -0.96).normalize(),
                    amplitude: 0.08,
                    wavelength: 3.9,
                    steepness: 0.18,
                    speed_scale: 1.45,
                },
            ],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WaterSample {
    pub height: f32,
    pub normal: Vec3,
    pub velocity: Vec3,
    pub foam_jacobian: f32,
}

impl OceanWeather {
    pub fn time_of_day_label_fr(&self) -> &'static str {
        if self.sun_elevation > 0.36 {
            "Jour Polaire Voilé"
        } else if self.sun_elevation > 0.03 {
            if self.day_cycle_phase < 0.45 || self.day_cycle_phase > 0.90 {
                "Crépuscule Cuivré"
            } else {
                "Aube Brumeuse"
            }
        } else if self.sun_elevation > -0.14 {
            "Heure Bleue Abyssale"
        } else {
            "Nuit Noire & Étoiles"
        }
    }

    /// Target environmental parameters for each weather regime.
    pub fn regime_targets(&self) -> (f32, f32, f32, f32, f32, f32) {
        // (wind_knots, wave_scale, choppiness, fog_density, rain_intensity, cloud_darkness)
        match self.regime {
            WeatherRegime::CalmFog => (7.0, 0.38, 0.58, 0.0068, 0.0, 0.36),
            WeatherRegime::FreshSwell => (19.0, 0.98, 1.04, 0.0028, 0.08, 0.26),
            WeatherRegime::ViolentStorm => (45.0, 2.30, 1.40, 0.0058, 0.85, 0.74),
            WeatherRegime::AbyssalSquall => (53.0, 2.70, 1.52, 0.0076, 1.0, 0.84),
        }
    }

    /// Real-time wind vector in m/s including turbulent gusts.
    pub fn wind_velocity_ms(&self) -> Vec3 {
        let knots_to_ms = 0.514_444;
        let speed = self.wind_speed_knots * self.gust_factor * knots_to_ms;
        Vec3::new(self.wind_dir.x * speed, 0.0, self.wind_dir.y * speed)
    }

    /// Exact Gerstner wave height, surface normal, orbital velocity, and breaking-crest Jacobian
    /// at world coordinates `(x, z)`. Synchronized with `assets/shaders/ocean.wesl`.
    pub fn sample_water(&self, x: f32, z: f32) -> WaterSample {
        let pos = Vec2::new(x, z);
        let g = 9.81_f32;

        // Attenuate big ocean swell slightly in very shallow water near island shoreline
        let bed = seabed_height(x, z);
        let depth = (0.0 - bed).max(0.2);
        let shoaling = (depth / 12.0).clamp(0.28, 1.0);

        let mut height = 0.0_f32;
        let mut d_dx = Vec3::new(1.0, 0.0, 0.0);
        let mut d_dz = Vec3::new(0.0, 0.0, 1.0);
        let mut vel = Vec3::ZERO;
        let mut j_xx = 1.0_f32;
        let mut j_zz = 1.0_f32;
        let mut j_xz = 0.0_f32;

        for w in &self.waves {
            let k = std::f32::consts::TAU / w.wavelength;
            let amp = w.amplitude * self.wave_scale * shoaling;
            let omega = (g * k).sqrt() * w.speed_scale;
            let q = (w.steepness * self.choppiness / (k * amp.max(0.001) * 6.0)).clamp(0.0, 0.24);

            let phase = k * w.dir.dot(pos) - omega * self.time;
            let (s, c) = phase.sin_cos();

            height += amp * s;

            let ka = k * amp;
            let qka = q * ka;

            d_dx.x -= qka * w.dir.x * w.dir.x * s;
            d_dx.y += ka * w.dir.x * c;
            d_dx.z -= qka * w.dir.x * w.dir.y * s;

            d_dz.x -= qka * w.dir.x * w.dir.y * s;
            d_dz.y += ka * w.dir.y * c;
            d_dz.z -= qka * w.dir.y * w.dir.y * s;

            j_xx -= qka * w.dir.x * w.dir.x * s;
            j_zz -= qka * w.dir.y * w.dir.y * s;
            j_xz -= qka * w.dir.x * w.dir.y * s;

            // Orbital velocity of water particles
            vel.x += omega * amp * w.dir.x * c;
            vel.y += omega * amp * s;
            vel.z += omega * amp * w.dir.y * c;
        }

        // Local radial wave ring when a massive creature (Leviathan) breaches or passes beneath hull
        if self.disturbance_strength > 0.01 {
            let delta = pos - self.disturbance_pos;
            let dist = delta.length();
            if dist < 65.0 {
                let falloff = (1.0 - dist / 65.0).powi(2);
                let ring_phase = dist * 0.45 - self.time * 5.2;
                let swell = self.disturbance_strength * falloff * ring_phase.sin();
                height += swell;
                vel.y += self.disturbance_strength * falloff * 2.4 * ring_phase.cos();
            }
        }

        let normal = d_dz.cross(d_dx).normalize_or_zero();
        let normal = if normal.y <= 0.01 { Vec3::Y } else { normal };
        let jacobian = j_xx * j_zz - j_xz * j_xz;
        let foam = (1.08 - jacobian).clamp(0.0, 1.0);

        WaterSample {
            height,
            normal,
            velocity: vel,
            foam_jacobian: foam,
        }
    }
}

/// Center coordinates of the Rocky Lighthouse Outpost Island (Terre Ferme V1).
pub const ISLAND_CENTER: Vec2 = Vec2::new(135.0, 110.0);
/// Mooring pier tip where the ship can dock safely over deep water.
pub const PIER_START: Vec2 = Vec2::new(108.0, 92.0);
pub const PIER_END: Vec2 = Vec2::new(82.0, 74.0);
pub const PIER_DECK_HEIGHT: f32 = 2.15;
/// Center of the Deep Abyssal Trench (prime exploitation & anomaly zone).
pub const ABYSS_TRENCH_CENTER: Vec2 = Vec2::new(-210.0, -195.0);

/// Continuous procedural seabed & coastal island heightfield `y(x, z)` in meters.
/// `y < 0.0` is underwater seabed; `y > 0.0` is dry land (rocky island & cliffs).
pub fn seabed_height(x: f32, z: f32) -> f32 {
    let p = Vec2::new(x, z);

    // Multi-octave deterministic value/gradient FBM for realistic underwater ridges & crags
    let n1 = fbm_2d(p * 0.0085, 4);
    let n2 = fbm_2d(p * 0.038 + Vec2::new(17.3, -9.1), 3);
    let ridged = 1.0 - (fbm_2d(p * 0.021 + Vec2::new(-4.2, 11.8), 3) * 2.0 - 1.0).abs();

    // Baseline continental shelf depth (-28m to -46m)
    let mut h = -34.0 + (n1 - 0.5) * 22.0 + (n2 - 0.5) * 5.5 + ridged * 4.5;

    // Fishing bank plateau (-14m to -20m) around (-85, 95) — attracts dense fish schools & turtles
    let bank_dist = p.distance(Vec2::new(-85.0, 95.0));
    if bank_dist < 95.0 {
        let t = smoothstep(95.0, 22.0, bank_dist);
        h = h.lerp(-15.5 + (n2 - 0.5) * 3.5, t);
    }

    // Deep Abyssal Exploitation Trench (-125m) around ABYSS_TRENCH_CENTER
    let trench_dist = p.distance(ABYSS_TRENCH_CENTER);
    if trench_dist < 165.0 {
        let t = smoothstep(165.0, 28.0, trench_dist);
        h -= t * 88.0;
    }

    // Rocky Lighthouse Outpost Island rising smoothly above sea level (+15.5m summit)
    let isl_delta = p - ISLAND_CENTER;
    let angle = isl_delta.y.atan2(isl_delta.x);
    let shape_mod = 1.0 + 0.18 * (angle * 3.0 + 0.7).sin() + 0.11 * (angle * 5.0 - 1.2).cos();
    let eff_dist = isl_delta.length() / shape_mod;

    if eff_dist < 105.0 {
        let coastal_shelf = smoothstep(105.0, 36.0, eff_dist);
        let summit_cone = smoothstep(42.0, 6.0, eff_dist);
        let crag_detail = (fbm_2d(p * 0.11, 3) - 0.5) * 3.2 * smoothstep(55.0, 18.0, eff_dist);
        let island_y = -32.0 + coastal_shelf * 34.8 + summit_cone * 12.6 + crag_detail;
        h = h.max(island_y);
    }

    // Dredged navigation channel near the mooring pier head so the trawler never grounds while docking!
    let pier_seg_dist = distance_to_segment(p, PIER_START, PIER_END + Vec2::new(-12.0, -8.0));
    if pier_seg_dist < 18.0 && p.distance(ISLAND_CENTER) > 35.0 {
        let dredge = smoothstep(18.0, 5.0, pier_seg_dist);
        h = h.min((-8.5_f32).lerp(h, 1.0 - dredge));
    }

    h
}

/// Normal vector of the terrain/seabed at `(x, z)` via central finite differences.
pub fn seabed_normal(x: f32, z: f32) -> Vec3 {
    let eps = 0.65;
    let hx = seabed_height(x + eps, z) - seabed_height(x - eps, z);
    let hz = seabed_height(x, z + eps) - seabed_height(x, z - eps);
    Vec3::new(-hx, 2.0 * eps, -hz).normalize_or_zero()
}

/// Checks if a point `(x, z)` lies on the wooden mooring pier walkway and returns its deck height.
pub fn pier_walkway_height(x: f32, z: f32) -> Option<f32> {
    let p = Vec2::new(x, z);
    let d = distance_to_segment(p, PIER_START + Vec2::new(5.0, 3.5), PIER_END);
    if d <= 2.35 {
        Some(PIER_DECK_HEIGHT)
    } else {
        None
    }
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn distance_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared().max(1e-5);
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[inline]
fn hash21(p: Vec2) -> f32 {
    let p3 = (Vec3::new(p.x, p.y, p.x) * 0.1031).fract();
    let dot = p3.dot(Vec3::new(p3.y + 33.33, p3.z + 33.33, p3.x + 33.33));
    let q = p3 + Vec3::splat(dot);
    ((q.x + q.y) * q.z).fract().abs()
}

pub fn value_noise_2d(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p.fract();
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);

    let a = hash21(i);
    let b = hash21(i + Vec2::new(1.0, 0.0));
    let c = hash21(i + Vec2::new(0.0, 1.0));
    let d = hash21(i + Vec2::new(1.0, 1.0));

    let x1 = a + (b - a) * u.x;
    let x2 = c + (d - c) * u.x;
    x1 + (x2 - x1) * u.y
}

pub fn fbm_2d(mut p: Vec2, octaves: usize) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut norm = 0.0;
    let rot = Mat2::from_cols(Vec2::new(0.8, 0.6), Vec2::new(-0.6, 0.8));
    for _ in 0..octaves {
        sum += amp * value_noise_2d(p);
        norm += amp;
        p = rot * p * 2.03 + Vec2::new(13.7, 7.9);
        amp *= 0.5;
    }
    sum / norm.max(1e-5)
}

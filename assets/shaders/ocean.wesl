import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
};
@if(TONEMAP_IN_SHADER)
import bevy_core_pipeline::tonemapping::tone_mapping;

struct OceanShaderUniform {
    // (time, wave_scale, choppiness, lightning_flash)
    time_weather: vec4<f32>,
    // (wind_dir_x, wind_dir_z, wind_speed_ms, daylight_factor)
    wind_sun: vec4<f32>,
    // (sun_dir_x, sun_dir_y, sun_dir_z, twilight_warmth)
    sun_dir_warmth: vec4<f32>,
    // (ship_x, ship_z, ship_speed, ship_heading_rad)
    ship_wake: vec4<f32>,
    // (searchlight_dir_x, searchlight_dir_z, searchlight_power, bioluminescence)
    ship_beam_bio: vec4<f32>,
    // (disturb_x, disturb_z, disturb_strength, cloud_darkness)
    disturbance: vec4<f32>,
    // (island_x, island_z, fog_density, lighthouse_angle)
    island_info: vec4<f32>,
    // 6 directional Gerstner waves: (dir_x, dir_z, amplitude, wavelength)
    wave0: vec4<f32>,
    wave1: vec4<f32>,
    wave2: vec4<f32>,
    wave3: vec4<f32>,
    wave4: vec4<f32>,
    wave5: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> ocean_u: OceanShaderUniform;

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise2d(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm_ripples(p_in: vec2<f32>, t: f32, wind: vec2<f32>) -> f32 {
    var p = p_in;
    var v = 0.0;
    var a = 0.5;
    let rot = mat2x2<f32>(vec2<f32>(0.8, 0.6), vec2<f32>(-0.6, 0.8));
    for (var i = 0; i < 4; i = i + 1) {
        let drift = wind * t * (0.45 + f32(i) * 0.32);
        v += a * noise2d(p - drift);
        p = rot * p * 2.13 + vec2<f32>(11.7, 5.3);
        a *= 0.5;
    }
    return v;
}

struct GerstnerEval {
    disp: vec3<f32>,
    d_dx: vec3<f32>,
    d_dz: vec3<f32>,
}

fn accum_gerstner(
    w: vec4<f32>,
    steep_base: f32,
    speed_scale: f32,
    pos_xz: vec2<f32>,
    time: f32,
    wave_scale: f32,
    choppiness: f32,
    shoaling: f32,
    acc: ptr<function, GerstnerEval>,
) {
    let dir = normalize(w.xy);
    let wavelength = w.w;
    let k = 6.2831853 / wavelength;
    let amp = w.z * wave_scale * shoaling;
    let omega = sqrt(9.81 * k) * speed_scale;
    let q = clamp(steep_base * choppiness / (k * max(amp, 0.001) * 6.0), 0.0, 0.24);

    let phase = k * dot(dir, pos_xz) - omega * time;
    let s = sin(phase);
    let c = cos(phase);

    (*acc).disp.x += q * amp * dir.x * c;
    (*acc).disp.y += amp * s;
    (*acc).disp.z += q * amp * dir.y * c;

    let ka = k * amp;
    let qka = q * ka;

    (*acc).d_dx.x -= qka * dir.x * dir.x * s;
    (*acc).d_dx.y += ka * dir.x * c;
    (*acc).d_dx.z -= qka * dir.x * dir.y * s;

    (*acc).d_dz.x -= qka * dir.x * dir.y * s;
    (*acc).d_dz.y += ka * dir.y * c;
    (*acc).d_dz.z -= qka * dir.y * dir.y * s;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
    let base_world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));

    let pos_xz = base_world.xz;
    let time = ocean_u.time_weather.x;
    let wave_scale = ocean_u.time_weather.y;
    let choppiness = ocean_u.time_weather.z;

    // Shoaling attenuation near the rocky lighthouse island
    let isl_delta = pos_xz - ocean_u.island_info.xy;
    let isl_dist = length(isl_delta);
    let shoaling = clamp((isl_dist - 26.0) / 52.0, 0.28, 1.0);

    var eval: GerstnerEval;
    eval.disp = vec3<f32>(0.0, 0.0, 0.0);
    eval.d_dx = vec3<f32>(1.0, 0.0, 0.0);
    eval.d_dz = vec3<f32>(0.0, 0.0, 1.0);

    accum_gerstner(ocean_u.wave0, 0.34, 1.00, pos_xz, time, wave_scale, choppiness, shoaling, &eval);
    accum_gerstner(ocean_u.wave1, 0.32, 1.08, pos_xz, time, wave_scale, choppiness, shoaling, &eval);
    accum_gerstner(ocean_u.wave2, 0.28, 1.14, pos_xz, time, wave_scale, choppiness, shoaling, &eval);
    accum_gerstner(ocean_u.wave3, 0.25, 1.20, pos_xz, time, wave_scale, choppiness, shoaling, &eval);
    accum_gerstner(ocean_u.wave4, 0.22, 1.32, pos_xz, time, wave_scale, choppiness, shoaling, &eval);
    accum_gerstner(ocean_u.wave5, 0.18, 1.45, pos_xz, time, wave_scale, choppiness, shoaling, &eval);

    // Radial swell from emerging Leviathan / abyssal breach
    if ocean_u.disturbance.z > 0.01 {
        let d_vec = pos_xz - ocean_u.disturbance.xy;
        let d_len = length(d_vec);
        if d_len < 65.0 {
            let falloff = pow(1.0 - d_len / 65.0, 2.0);
            let phase = d_len * 0.45 - time * 5.2;
            eval.disp.y += ocean_u.disturbance.z * falloff * sin(phase);
        }
    }

    // Smooth vertical displacement attenuation toward far horizon clipmap edge
    let cam_dist = length(pos_xz - view.world_position.xz);
    let horizon_fade = 1.0 - smoothstep(320.0, 810.0, cam_dist);

    let displaced_world = vec3<f32>(
        base_world.x + eval.disp.x * horizon_fade,
        eval.disp.y * horizon_fade,
        base_world.z + eval.disp.z * horizon_fade,
    );

    let raw_n = normalize(cross(eval.d_dz, eval.d_dx));
    let world_n = normalize(mix(vec3<f32>(0.0, 1.0, 0.0), raw_n, horizon_fade));

    let j = eval.d_dx.x * eval.d_dz.z - eval.d_dx.z * eval.d_dz.x;
    let crest_foam = clamp(1.12 - j, 0.0, 1.0);

    out.world_position = vec4<f32>(displaced_world, 1.0);
    out.position = position_world_to_clip(displaced_world);
    out.world_normal = world_n;

    @if(VERTEX_UVS_A)
    out.uv = pos_xz * 0.08;

    @if(VERTEX_COLORS)
    out.color = vec4<f32>(crest_foam, eval.disp.y, shoaling, 1.0);

    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let world_pos = in.world_position.xyz;
    let time = ocean_u.time_weather.x;
    let wave_scale = ocean_u.time_weather.y;
    let lightning = ocean_u.time_weather.w;

    let wind_dir = normalize(ocean_u.wind_sun.xy);
    let wind_speed = ocean_u.wind_sun.z;
    let daylight = ocean_u.wind_sun.w;

    let sun_dir = normalize(ocean_u.sun_dir_warmth.xyz);
    let warmth = ocean_u.sun_dir_warmth.w;
    let cloud_dark = ocean_u.disturbance.w;
    let fog_density = ocean_u.island_info.z;

    let to_cam = view.world_position.xyz - world_pos;
    let cam_dist = length(to_cam);
    let V = to_cam / max(cam_dist, 0.001);

    // Fine capillary wind ripples via analytical FBM gradient
    let detail_fade = 1.0 - smoothstep(22.0, 215.0, cam_dist);
    let eps = 0.14;
    let p_uv = world_pos.xz * 0.75;
    let h0 = fbm_ripples(p_uv, time, wind_dir);
    let hx = fbm_ripples(p_uv + vec2<f32>(eps, 0.0), time, wind_dir) - h0;
    let hz = fbm_ripples(p_uv + vec2<f32>(0.0, eps), time, wind_dir) - h0;
    let ripple_strength = (0.19 + clamp(wind_speed * 0.013, 0.0, 0.30)) * detail_fade;

    let N = normalize(in.world_normal + vec3<f32>(-hx / eps, 0.0, -hz / eps) * ripple_strength);
    let ndotv = clamp(dot(N, V), 0.0, 1.0);
    let fresnel = 0.03 + 0.97 * pow(1.0 - ndotv, 4.4);

    // 1. Water body volume color (deep abyssal blue-petrol -> luminous coastal jade near island)
    let isl_dist = length(world_pos.xz - ocean_u.island_info.xy);
    let coastal_factor = 1.0 - smoothstep(28.0, 86.0, isl_dist);

    let night_deep = vec3<f32>(0.010, 0.028, 0.046);
    let day_deep = vec3<f32>(0.026, 0.095, 0.145);
    let deep_body = mix(night_deep, day_deep, 0.22 + daylight * 0.78) * (1.0 - cloud_dark * 0.38);

    let coastal_body = mix(vec3<f32>(0.024, 0.088, 0.105), vec3<f32>(0.055, 0.24, 0.26), 0.25 + daylight * 0.75)
        * (1.0 - cloud_dark * 0.32);

    var water_col = mix(deep_body, coastal_body, coastal_factor);

    // 2. Subsurface Scattering (SSS) emerald-turquoise glow through elevated thin wave crests
    let primary_light_dir = select(
        normalize(vec3<f32>(-sun_dir.x, max(-sun_dir.y + 0.28, 0.22), -sun_dir.z)),
        normalize(vec3<f32>(sun_dir.x, max(sun_dir.y, 0.06), sun_dir.z)),
        sun_dir.y > -0.06
    );
    let is_sun_up = smoothstep(-0.08, 0.08, sun_dir.y);

    let crest_h = clamp((world_pos.y + 0.35) / max(1.15, wave_scale * 1.55), 0.0, 1.0);
    let back_lit = pow(clamp(dot(V, -primary_light_dir + N * 0.48), 0.0, 1.0), 3.0);
    let sss_hue = mix(vec3<f32>(0.03, 0.18, 0.22), vec3<f32>(0.07, 0.42, 0.36), is_sun_up);
    water_col += sss_hue * (back_lit * 0.95 + crest_h * 0.36) * (0.35 + daylight * 0.75) * (1.0 - cloud_dark * 0.30);

    // 3. Analytical Sky Reflection matching SkyDome directional horizon & zenith
    let R = reflect(-V, N);
    let r_elev = clamp(R.y, 0.0, 1.0);
    let sky_zen = mix(
        mix(vec3<f32>(0.015, 0.032, 0.058), vec3<f32>(0.11, 0.24, 0.38), daylight),
        vec3<f32>(0.055, 0.12, 0.20),
        warmth * 0.65
    );
    let sky_hor_base = mix(
        mix(vec3<f32>(0.035, 0.068, 0.10), vec3<f32>(0.38, 0.52, 0.62), daylight),
        vec3<f32>(0.18, 0.27, 0.35),
        warmth * 0.55
    );
    let refl_az = clamp(dot(normalize(vec2<f32>(R.x, R.z)), normalize(vec2<f32>(sun_dir.x, sun_dir.z))), 0.0, 1.0);
    let warm_refl = mix(vec3<f32>(0.90, 0.38, 0.14), vec3<f32>(1.10, 0.70, 0.30), refl_az)
        * pow(refl_az, 2.2) * warmth * exp(-r_elev * 4.5) * (1.1 - cloud_dark * 0.5);
    let refl_sky = mix(sky_hor_base + warm_refl, sky_zen, pow(r_elev, 0.55))
        + vec3<f32>(0.65, 0.78, 0.98) * lightning * 0.90;

    water_col = mix(water_col, refl_sky, clamp(fresnel * 0.88, 0.05, 0.92));

    // 4. Shimmering Sun / Moon Specular Glitter Path across the waves
    let H = normalize(primary_light_dir + V);
    let ndoth = clamp(dot(N, H), 0.0, 1.0);
    let spec_sharp = pow(ndoth, 220.0) * 3.4;
    let spec_broad = pow(ndoth, 28.0) * 0.42;
    let sun_spec_col = mix(vec3<f32>(1.15, 0.98, 0.84), vec3<f32>(1.35, 0.68, 0.26), warmth);
    let moon_spec_col = vec3<f32>(0.42, 0.58, 0.78);
    let spec_tint = mix(moon_spec_col, sun_spec_col, is_sun_up);
    water_col += spec_tint * (spec_sharp + spec_broad) * (1.0 - cloud_dark * 0.68);

    // 5. Dynamic Artificial Maritime Lights reflecting directly on water waves:
    // 5a. Ship Bow Searchlight cone reflection on the sea ahead
    let ship_pos = ocean_u.ship_wake.xy;
    let beam_dir = normalize(ocean_u.ship_beam_bio.xy + vec2<f32>(0.0001, 0.0001));
    let beam_power = ocean_u.ship_beam_bio.z;
    let rel_ship = world_pos.xz - ship_pos;
    let dist_ship = length(rel_ship);
    if beam_power > 0.02 && dist_ship > 3.0 && dist_ship < 145.0 {
        let dir_from_ship = rel_ship / dist_ship;
        let cone_align = clamp(dot(dir_from_ship, beam_dir), 0.0, 1.0);
        let cone_mask = smoothstep(0.84, 0.985, cone_align) * (1.0 - dist_ship / 145.0);
        let ripple_glint = 0.45 + 1.35 * pow(clamp(dot(N, normalize(vec3<f32>(-dir_from_ship.x, 0.45, -dir_from_ship.y) + V)), 0.0, 1.0), 14.0);
        water_col += vec3<f32>(0.95, 0.88, 0.68) * cone_mask * beam_power * ripple_glint * 0.85;
    }

    // 5b. Rotating Island Lighthouse beam sweeping across the dark swells
    let lh_angle = ocean_u.island_info.w;
    let lh_dir = vec2<f32>(cos(lh_angle), sin(lh_angle));
    if isl_dist > 18.0 && isl_dist < 285.0 {
        let dir_from_isl = (world_pos.xz - ocean_u.island_info.xy) / isl_dist;
        let lh_align = clamp(dot(dir_from_isl, lh_dir), 0.0, 1.0);
        let lh_cone = smoothstep(0.92, 0.996, lh_align) * (1.0 - isl_dist / 285.0);
        water_col += vec3<f32>(1.05, 0.84, 0.42) * lh_cone * 0.72;
    }

    // 6. Sea Foam: Breaking Jacobian crests + Ship hull ring & Kelvin V-wake + Island surf + Bioluminescence
    var jacobian_foam = 0.0;
    @if(VERTEX_COLORS) {
        jacobian_foam = in.color.r;
    }
    let foam_noise = fbm_ripples(world_pos.xz * 1.45 + vec2<f32>(3.1, -2.7), time * 0.6, wind_dir);
    let crest_mask = smoothstep(0.22, 0.70, jacobian_foam * (0.68 + foam_noise * 0.75))
        * clamp(wave_scale * 0.68, 0.16, 1.25);

    let ship_spd = ocean_u.ship_wake.z;
    let heading = ocean_u.ship_wake.w;
    let fwd = vec2<f32>(sin(heading), cos(heading));
    let right = vec2<f32>(fwd.y, -fwd.x);
    let along = dot(rel_ship, -fwd);
    let across = abs(dot(rel_ship, right));

    var wake_foam = 0.0;
    let hull_ellip = length(vec2<f32>(dot(rel_ship, right) / 3.45, dot(rel_ship, fwd) / 9.3));
    if hull_ellip > 0.80 && hull_ellip < 1.42 {
        let ring = 1.0 - abs(hull_ellip - 1.08) / 0.32;
        wake_foam += clamp(ring, 0.0, 1.0) * (0.38 + clamp(ship_spd * 0.14, 0.0, 0.65)) * (0.35 + 0.65 * foam_noise);
    }
    if along > 1.8 && along < 64.0 && ship_spd > 0.3 {
        let half_w = 1.85 + along * 0.165;
        if across < half_w {
            let edge = 1.0 - smoothstep(half_w * 0.42, half_w, across);
            let decay = 1.0 - along / 64.0;
            wake_foam += edge * decay * clamp(ship_spd / 7.0, 0.0, 1.0) * (0.45 + 0.55 * foam_noise);
        }
    }

    // Island shoreline breaking surf rings
    var surf_foam = 0.0;
    if isl_dist > 26.0 && isl_dist < 58.0 {
        let surf_band = sin(isl_dist * 0.75 + time * 2.6) * 0.5 + 0.5;
        let band_env = 1.0 - abs(isl_dist - 42.0) / 16.0;
        surf_foam = clamp(band_env, 0.0, 1.0) * smoothstep(0.40, 0.85, surf_band * foam_noise * 1.5) * 0.82;
    }

    // Leviathan breach turbulent froth
    var breach_foam = 0.0;
    if ocean_u.disturbance.z > 0.05 {
        let d_b = length(world_pos.xz - ocean_u.disturbance.xy);
        if d_b < 20.0 {
            breach_foam = (1.0 - d_b / 20.0) * clamp(ocean_u.disturbance.z * 0.48, 0.0, 0.95) * (0.5 + 0.5 * foam_noise);
        }
    }

    let total_foam = clamp(crest_mask + wake_foam + surf_foam + breach_foam, 0.0, 1.0);
    let foam_lit = mix(
        vec3<f32>(0.24, 0.32, 0.38),
        mix(vec3<f32>(0.82, 0.87, 0.90), vec3<f32>(0.94, 0.78, 0.64), warmth * 0.55),
        0.22 + daylight * 0.78
    ) * (1.0 - cloud_dark * 0.30) + vec3<f32>(0.55, 0.65, 0.85) * lightning * 0.6;

    water_col = mix(water_col, foam_lit, total_foam * 0.88);

    // Eerie abyssal bioluminescence in wake, breach froth & deep trench swells at dusk/night!
    let bio = ocean_u.ship_beam_bio.w;
    if bio > 0.01 {
        let trench_glow = smoothstep(145.0, 25.0, length(world_pos.xz - vec2<f32>(-210.0, -195.0)));
        let bio_mask = clamp((wake_foam * 0.85 + breach_foam * 1.4 + crest_mask * trench_glow * 0.9), 0.0, 1.0);
        water_col += vec3<f32>(0.08, 0.82, 0.68) * bio_mask * bio * (1.0 - daylight * 0.65);
    }

    // 7. Seamless Directional Exponential-Squared Horizon Fog matching SkyDome horizon!
    let view_az = clamp(dot(normalize(vec2<f32>(-V.x, -V.z)), normalize(vec2<f32>(sun_dir.x, sun_dir.z))), 0.0, 1.0);
    let fog_warm = mix(vec3<f32>(0.90, 0.38, 0.14), vec3<f32>(1.05, 0.68, 0.28), view_az)
        * pow(view_az, 2.2) * warmth * (1.15 - cloud_dark * 0.55);
    let fog_horizon_col = (sky_hor_base + fog_warm) + vec3<f32>(0.45, 0.54, 0.72) * lightning * 0.65;

    let eff_fog_d = fog_density * cam_dist;
    let exp_fog = 1.0 - exp(-(eff_fog_d * eff_fog_d));
    let edge_blend = smoothstep(540.0, 845.0, cam_dist);
    let final_fog = clamp(max(exp_fog, edge_blend), 0.0, 1.0);

    var out_col = vec4<f32>(mix(water_col, fog_horizon_col, final_fog), 1.0);

    @if(TONEMAP_IN_SHADER)
    out_col = tone_mapping(out_col, view.color_grading);

    var out: FragmentOutput;
    out.color = out_col;
    return out;
}

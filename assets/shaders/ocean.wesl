import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::view,
};

struct OceanShaderUniform {
    // (time, wave_scale, choppiness, lightning_flash)
    time_weather: vec4<f32>,
    // (wind_dir_x, wind_dir_z, wind_speed_ms, sun_elevation)
    wind_sun: vec4<f32>,
    // (ship_x, ship_z, ship_speed, ship_heading_rad)
    ship_wake: vec4<f32>,
    // (disturb_x, disturb_z, disturb_strength, cloud_darkness)
    disturbance: vec4<f32>,
    // (island_x, island_z, fog_density, rain_intensity)
    island_info: vec4<f32>,
    // 6 directional Gerstner waves: (dir_x, dir_z, amplitude, wavelength)
    wave0: vec4<f32>,
    wave1: vec4<f32>,
    wave2: vec4<f32>,
    wave3: vec4<f32>,
    wave4: vec4<f32>,
    wave5: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100)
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
    jacobian: f32,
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
    var base_world = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));

    let pos_xz = base_world.xz;
    let time = ocean_u.time_weather.x;
    let wave_scale = ocean_u.time_weather.y;
    let choppiness = ocean_u.time_weather.z;

    // Shoaling attenuation near the rocky lighthouse island
    let isl_delta = pos_xz - ocean_u.island_info.xy;
    let isl_dist = length(isl_delta);
    let shoaling = clamp((isl_dist - 26.0) / 48.0, 0.30, 1.0);

    var eval: GerstnerEval;
    eval.disp = vec3<f32>(0.0, 0.0, 0.0);
    eval.d_dx = vec3<f32>(1.0, 0.0, 0.0);
    eval.d_dz = vec3<f32>(0.0, 0.0, 1.0);
    eval.jacobian = 1.0;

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

    // Distance fade of vertical displacement near far horizon clipmap edge
    let cam_dist = length(pos_xz - view.world_position.xz);
    let horizon_fade = 1.0 - smoothstep(320.0, 780.0, cam_dist);

    let displaced_world = vec3<f32>(
        base_world.x + eval.disp.x * horizon_fade,
        eval.disp.y * horizon_fade,
        base_world.z + eval.disp.z * horizon_fade,
    );

    let raw_n = normalize(cross(eval.d_dz, eval.d_dx));
    let world_n = normalize(mix(vec3<f32>(0.0, 1.0, 0.0), raw_n, horizon_fade));

    let j = eval.d_dx.x * eval.d_dz.z - eval.d_dx.z * eval.d_dz.x;
    let crest_foam = clamp(1.10 - j, 0.0, 1.0);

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
fn fragment(
    vertex_output: VertexOutput,
    @builtin(front_facing) is_front: bool,
) -> FragmentOutput {
    var in = vertex_output;
    let world_pos = in.world_position.xyz;
    let time = ocean_u.time_weather.x;
    let wind_dir = normalize(ocean_u.wind_sun.xy);
    let wind_speed = ocean_u.wind_sun.z;
    let lightning = ocean_u.time_weather.w;
    let cloud_dark = ocean_u.disturbance.w;

    // Fine capillary wind ripples via analytical gradient of procedural FBM
    let cam_dist = length(world_pos - view.world_position);
    let detail_fade = 1.0 - smoothstep(18.0, 190.0, cam_dist);
    let eps = 0.14;
    let p_uv = world_pos.xz * 0.72;
    let h0 = fbm_ripples(p_uv, time, wind_dir);
    let hx = fbm_ripples(p_uv + vec2<f32>(eps, 0.0), time, wind_dir) - h0;
    let hz = fbm_ripples(p_uv + vec2<f32>(0.0, eps), time, wind_dir) - h0;
    let ripple_strength = (0.16 + clamp(wind_speed * 0.012, 0.0, 0.28)) * detail_fade;

    let fine_n = normalize(in.world_normal + vec3<f32>(-hx / eps, 0.0, -hz / eps) * ripple_strength);
    in.world_normal = fine_n;

    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.N = fine_n;

    let V = normalize(view.world_position - world_pos);
    let ndotv = clamp(dot(fine_n, V), 0.0, 1.0);
    let fresnel = pow(1.0 - ndotv, 4.2);

    // Deep abyssal ink-blue vs shallow coastal turquoise around the island
    let isl_dist = length(world_pos.xz - ocean_u.island_info.xy);
    let coastal_factor = 1.0 - smoothstep(26.0, 74.0, isl_dist);
    let abyss_color = mix(
        vec3<f32>(0.016, 0.052, 0.082),
        vec3<f32>(0.010, 0.028, 0.048),
        cloud_dark
    );
    let coastal_color = vec3<f32>(0.035, 0.145, 0.162) * (1.0 - cloud_dark * 0.45);
    var water_albedo = mix(abyss_color, coastal_color, coastal_factor);

    // Subsurface Scattering (SSS) emerald-jade translucency through thin elevated wave crests
    let wave_h = world_pos.y;
    let crest_thinness = clamp((wave_h + 0.35) / max(1.2, ocean_u.time_weather.y * 1.65), 0.0, 1.0);
    let sun_dir = normalize(vec3<f32>(-0.55, max(ocean_u.wind_sun.w, 0.08), -0.48));
    let back_scatter = pow(clamp(dot(V, -sun_dir + fine_n * 0.52), 0.0, 1.0), 3.2);
    let up_scatter = clamp(fine_n.y, 0.0, 1.0) * crest_thinness;
    let sss_tint = vec3<f32>(0.04, 0.28, 0.26) * (back_scatter * 0.90 + up_scatter * 0.42) * (1.0 - cloud_dark * 0.35);
    water_albedo += sss_tint;

    // Sky reflection tint modulated by Fresnel & lightning flashes
    let sky_slate = mix(
        vec3<f32>(0.24, 0.34, 0.44),
        vec3<f32>(0.085, 0.125, 0.175),
        cloud_dark
    ) + vec3<f32>(0.65, 0.74, 0.92) * lightning * 0.85;
    water_albedo = mix(water_albedo, sky_slate * 0.72, fresnel * 0.76);

    // Foam: 1) Breaking Jacobian crests, 2) Ship bow/stern wake, 3) Island coastal surf
    var jacobian_foam = 0.0;
    @if(VERTEX_COLORS) {
        jacobian_foam = in.color.r;
    }
    let foam_noise = fbm_ripples(world_pos.xz * 1.45 + vec2<f32>(3.1, -2.7), time * 0.6, wind_dir);
    let crest_mask = smoothstep(0.24, 0.72, jacobian_foam * (0.65 + foam_noise * 0.75))
        * clamp(ocean_u.time_weather.y * 0.65, 0.15, 1.25);

    // Ship Kelvin/turbulent wake trail behind the hull
    let ship_pos = ocean_u.ship_wake.xy;
    let ship_spd = ocean_u.ship_wake.z;
    let heading = ocean_u.ship_wake.w;
    let fwd = vec2<f32>(sin(heading), cos(heading));
    let right = vec2<f32>(fwd.y, -fwd.x);
    let rel = world_pos.xz - ship_pos;
    let along = dot(rel, -fwd); // positive behind stern
    let across = abs(dot(rel, right));

    var wake_foam = 0.0;
    // Hull perimeter splash ring
    let hull_ellip = length(vec2<f32>(dot(rel, right) / 3.4, dot(rel, fwd) / 9.2));
    if hull_ellip > 0.82 && hull_ellip < 1.38 {
        let ring = 1.0 - abs(hull_ellip - 1.08) / 0.30;
        wake_foam += clamp(ring, 0.0, 1.0) * (0.35 + clamp(ship_spd * 0.12, 0.0, 0.65)) * foam_noise;
    }
    // Trailing V-wake behind stern
    if along > 2.0 && along < 58.0 && ship_spd > 0.4 {
        let half_w = 1.8 + along * 0.16;
        if across < half_w {
            let edge = 1.0 - smoothstep(half_w * 0.45, half_w, across);
            let decay = 1.0 - along / 58.0;
            wake_foam += edge * decay * clamp(ship_spd / 7.5, 0.0, 1.0) * (0.45 + 0.55 * foam_noise);
        }
    }

    // Island shoreline breaking surf
    var surf_foam = 0.0;
    if isl_dist > 28.0 && isl_dist < 56.0 {
        let surf_band = sin(isl_dist * 0.75 + time * 2.6) * 0.5 + 0.5;
        let band_env = 1.0 - abs(isl_dist - 42.0) / 14.0;
        surf_foam = clamp(band_env, 0.0, 1.0) * smoothstep(0.45, 0.88, surf_band * foam_noise * 1.45) * 0.75;
    }

    // Leviathan breach foam
    var breach_foam = 0.0;
    if ocean_u.disturbance.z > 0.05 {
        let d_b = length(world_pos.xz - ocean_u.disturbance.xy);
        if d_b < 18.0 {
            breach_foam = (1.0 - d_b / 18.0) * clamp(ocean_u.disturbance.z * 0.45, 0.0, 0.95) * (0.5 + 0.5 * foam_noise);
        }
    }

    let total_foam = clamp(crest_mask + wake_foam + surf_foam + breach_foam, 0.0, 1.0);
    let foam_albedo = vec3<f32>(0.76, 0.82, 0.86) * (1.0 - cloud_dark * 0.35 + lightning * 0.5);

    pbr_input.material.base_color = vec4<f32>(mix(water_albedo, foam_albedo, total_foam), 1.0);
    pbr_input.material.perceptual_roughness = mix(0.065 + ocean_u.island_info.w * 0.05, 0.68, total_foam);
    pbr_input.material.metallic = 0.02;
    pbr_input.material.reflectance = mix(0.62, 0.22, total_foam);

    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}

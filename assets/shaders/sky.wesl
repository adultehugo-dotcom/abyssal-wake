import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    mesh_functions,
    view_transformations::position_world_to_clip,
    mesh_view_bindings::view,
};
@if(TONEMAP_IN_SHADER)
import bevy_core_pipeline::tonemapping::tone_mapping;

struct SkyShaderUniform {
    // (time, daylight_factor, twilight_warmth, cloud_darkness)
    time_cycle: vec4<f32>,
    // (sun_x, sun_y, sun_z, lightning_flash)
    sun_lightning: vec4<f32>,
    // (wind_x, wind_z, fog_density, anomaly_interference)
    wind_atmo: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0)
var<uniform> sky_u: SkyShaderUniform;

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

fn fbm_clouds(p_in: vec2<f32>) -> f32 {
    var p = p_in;
    var sum = 0.0;
    var amp = 0.52;
    let rot = mat2x2<f32>(vec2<f32>(0.80, 0.60), vec2<f32>(-0.60, 0.80));
    for (var i = 0; i < 5; i = i + 1) {
        sum += amp * noise2d(p);
        p = rot * p * 2.07 + vec2<f32>(7.3, 13.1);
        amp *= 0.5;
    }
    return sum;
}

@vertex
fn vertex(vertex_no_morph: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(vertex_no_morph, vertex_no_morph.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_no_morph.instance_index);
    let world_pos = mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));

    out.world_position = world_pos;
    out.position = position_world_to_clip(world_pos.xyz);
    out.world_normal = normalize(vertex.position);

    @if(VERTEX_UVS_A)
    out.uv = vec2<f32>(0.0, 0.0);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_no_morph.instance_index;

    return out;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let dir = normalize(in.world_position.xyz - view.world_position.xyz);
    let time = sky_u.time_cycle.x;
    let daylight = sky_u.time_cycle.y;
    let warmth = sky_u.time_cycle.z;
    let cloud_dark = sky_u.time_cycle.w;
    let sun_dir = normalize(sky_u.sun_lightning.xyz);
    let lightning = sky_u.sun_lightning.w;
    let wind = sky_u.wind_atmo.xy;
    let anomaly = sky_u.wind_atmo.w;

    let elev = clamp(dir.y, -0.15, 1.0);
    let up_t = pow(clamp(elev, 0.0, 1.0), 0.55);

    // Base zenith & horizon sky colors across Day -> Golden Twilight -> Abyssal Night
    let night_zenith = vec3<f32>(0.012, 0.024, 0.045);
    let day_zenith = vec3<f32>(0.11, 0.24, 0.38);
    let twilight_zenith = vec3<f32>(0.045, 0.105, 0.185);

    var zenith_col = mix(night_zenith, day_zenith, daylight);
    zenith_col = mix(zenith_col, twilight_zenith, warmth * 0.65);

    let night_horizon = vec3<f32>(0.032, 0.062, 0.092);
    let day_horizon = vec3<f32>(0.38, 0.52, 0.62);
    let twilight_base_horizon = vec3<f32>(0.16, 0.25, 0.33);

    var horizon_col = mix(night_horizon, day_horizon, daylight);
    horizon_col = mix(horizon_col, twilight_base_horizon, warmth * 0.55);

    // Directional copper-gold sunset / sunrise glow around sun azimuth
    let sun_az_dot = clamp(dot(normalize(vec3<f32>(dir.x, 0.0, dir.z)), normalize(vec3<f32>(sun_dir.x, 0.0, sun_dir.z))), 0.0, 1.0);
    let horizon_band = exp(-abs(elev) * 5.8);
    let warm_glow_col = mix(vec3<f32>(0.92, 0.38, 0.14), vec3<f32>(1.05, 0.68, 0.28), clamp(sun_az_dot, 0.0, 1.0));
    let sun_glow = warm_glow_col * pow(sun_az_dot, 2.2) * horizon_band * warmth * (1.15 - cloud_dark * 0.55);

    var sky_col = mix(horizon_col, zenith_col, up_t) + sun_glow;

    // Eerie greenish-sickly abyssal tint during heavy horror anomaly events
    if anomaly > 0.02 {
        sky_col = mix(sky_col, vec3<f32>(0.04, 0.13, 0.11), anomaly * 0.32 * horizon_band);
    }

    // Stars emerging in the upper dome during twilight & night
    let star_vis = (1.0 - smoothstep(0.18, 0.68, daylight)) * smoothstep(0.03, 0.32, elev) * (1.0 - cloud_dark * 0.80);
    if star_vis > 0.01 {
        let star_uv = dir.xz / (dir.y + 0.18) * 145.0;
        let cell = floor(star_uv);
        let local = fract(star_uv) - vec2<f32>(0.5, 0.5);
        let h = hash21(cell);
        if h > 0.968 {
            let twinkle = 0.65 + 0.35 * sin(time * (2.2 + h * 6.0) + h * 40.0);
            let dist = length(local);
            let spark = smoothstep(0.24, 0.02, dist) * twinkle;
            sky_col += vec3<f32>(0.78, 0.88, 1.0) * spark * star_vis * 1.4;
        }
    }

    // Sun disc & Mie scattering corona
    let sun_cos = dot(dir, sun_dir);
    if sun_dir.y > -0.10 {
        let sun_vis = smoothstep(-0.10, 0.06, sun_dir.y) * (1.0 - cloud_dark * 0.72);
        let mie_halo = pow(clamp(sun_cos, 0.0, 1.0), 18.0) * 0.65 + pow(clamp(sun_cos, 0.0, 1.0), 160.0) * 1.4;
        let disc = smoothstep(0.9986, 0.9994, sun_cos) * 3.8;
        let sun_tint = mix(vec3<f32>(1.2, 0.96, 0.78), vec3<f32>(1.35, 0.58, 0.22), warmth);
        sky_col += sun_tint * (mie_halo + disc) * sun_vis;
    }

    // Cold silvery Moon disc opposite the sun during deep twilight / night
    let moon_dir = normalize(vec3<f32>(-sun_dir.x, max(-sun_dir.y + 0.28, 0.22), -sun_dir.z));
    let moon_vis = (1.0 - smoothstep(0.15, 0.62, daylight)) * (1.0 - cloud_dark * 0.65);
    if moon_vis > 0.01 {
        let moon_cos = dot(dir, moon_dir);
        let moon_halo = pow(clamp(moon_cos, 0.0, 1.0), 32.0) * 0.36;
        let moon_disc = smoothstep(0.9990, 0.9995, moon_cos) * 2.2;
        sky_col += vec3<f32>(0.62, 0.78, 0.95) * (moon_halo + moon_disc) * moon_vis;
    }

    // Dynamic drifting marine FBM cloud deck above the horizon
    if elev > -0.02 {
        let proj_uv = dir.xz / max(elev + 0.14, 0.08);
        let drift = wind * (time * 0.045);
        let c1 = fbm_clouds(proj_uv * 0.72 - drift);
        let c2 = fbm_clouds(proj_uv * 1.65 - drift * 1.35 + vec2<f32>(4.2, -3.1));
        let raw_cloud = c1 * 0.68 + c2 * 0.32;
        let coverage = mix(0.42, 0.24, cloud_dark);
        let cloud_mask = smoothstep(coverage, coverage + 0.36, raw_cloud) * smoothstep(-0.01, 0.16, elev);

        let cloud_base_dark = mix(vec3<f32>(0.035, 0.055, 0.080), vec3<f32>(0.22, 0.28, 0.34), daylight)
            * (1.0 - cloud_dark * 0.48);
        // Warm copper-amber underlighting on cloud bellies at twilight!
        let under_lit = warm_glow_col * (0.28 + 0.72 * pow(sun_az_dot, 1.6)) * warmth * (1.0 - raw_cloud * 0.45);
        let lightning_lit = vec3<f32>(0.75, 0.86, 1.05) * lightning * 1.35;
        let cloud_col = cloud_base_dark + under_lit * 0.85 + lightning_lit;

        sky_col = mix(sky_col, cloud_col, cloud_mask * (0.68 + cloud_dark * 0.26));
    }

    // Storm lightning sky flash
    sky_col += vec3<f32>(0.45, 0.54, 0.72) * lightning * 0.65;

    // Darken slightly during heavy cloud cover, while preserving bright readable twilight contrast
    var out_col = vec4<f32>(max(sky_col, vec3<f32>(0.01, 0.02, 0.03)), 1.0);

    @if(TONEMAP_IN_SHADER)
    out_col = tone_mapping(out_col, view.color_grading);

    var out: FragmentOutput;
    out.color = out_col;
    return out;
}

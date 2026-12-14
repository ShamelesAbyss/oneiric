struct Uniforms {
    view: vec4<f32>,     // origin in habitat space, then visible span
    scene: vec4<f32>,    // effect phase, detail budget, canvas aspect, linear target
    dimensions: vec4<f32>,
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var field: texture_2d<f32>;
@group(0) @binding(2) var linear_sampler: sampler;

struct Point {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn fullscreen(@builtin(vertex_index) i: u32) -> Point {
    let points = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    let p = points[i];
    var output: Point;
    output.position = vec4(p, 0.0, 1.0);
    output.uv = p * vec2(0.5, -0.5) + vec2(0.5);
    return output;
}

fn hash(p: vec2<f32>) -> f32 {
    let q = fract(p * vec2(0.1277, 0.1733));
    return fract(dot(q, q.yx + vec2(17.17, 9.53)) * (q.x + q.y + 7.0));
}

@fragment
fn shade(point: Point) -> @location(0) vec4<f32> {
    let uv = u.view.xy + point.uv * u.view.zw;
    let aspect_pos = (point.uv - vec2(0.5)) * vec2(u.scene.z, 1.0);
    let stage_glow = 1.0 - smoothstep(0.05, 0.95, length(aspect_pos));
    var rgb = mix(vec3(0.019, 0.014, 0.034), vec3(0.067, 0.047, 0.104), stage_glow);
    let domain_distance = max(max(-uv.x, uv.x - 1.0), max(-uv.y, uv.y - 1.0));
    let domain = 1.0 - smoothstep(0.0, 0.006, domain_distance);
    let stored = textureSample(field, linear_sampler, clamp(uv, vec2(0.0), vec2(1.0)));
    let food = stored.r;
    let hazard = stored.g;
    let texture_step = 1.0 / u.dimensions.xy;
    let gradient = vec2(
        textureSample(field, linear_sampler, clamp(uv + vec2(texture_step.x, 0.0), vec2(0.0), vec2(1.0))).r - food,
        textureSample(field, linear_sampler, clamp(uv + vec2(0.0, texture_step.y), vec2(0.0), vec2(1.0))).r - food
    );
    let flow = sin(uv.x * 16.0 + uv.y * 23.0 + 8.0 * food + u.scene.x * 0.73)
        * sin(uv.y * 16.0 - uv.x * 17.0 + u.scene.x * 0.41);
    let terrace = abs(fract((food + flow * 0.022) * 5.0) - 0.5);
    let edge = smoothstep(0.34, 0.49, terrace);
    let mineral = vec3(0.067, 0.048, 0.153) + food * vec3(0.055, 0.150, 0.184);
    let violet = vec3(0.286, 0.135, 0.475) * edge * (0.35 + food * 0.62);
    let rose = pow(hazard, 2.5) * vec3(0.23, 0.046, 0.122);
    let gleam = smoothstep(0.065, 0.27, length(gradient)) * vec3(0.038, 0.089, 0.127);
    let filaments = mineral + violet + rose + gleam + max(flow, 0.0) * vec3(0.062, 0.053, 0.098);
    var sparks = 0.0;
    if u.scene.y > 0.0 {
        let grains = uv * (u.dimensions.xy * 4.0);
        let seed = hash(floor(grains));
        let glint = (1.0 - smoothstep(0.04, 0.19, length(fract(grains) - vec2(seed, 0.43))));
        let pulse = sin(seed * 10.0 + u.scene.x * 0.9);
        sparks = select(0.0, glint * food * (0.35 + 0.65 * pulse * pulse), seed > 0.94);
    }
    var habitat = filaments * 0.64 + sparks * vec3(0.22, 0.46, 0.47);
    if u.dimensions.z > 0.5 && u.dimensions.z < 1.5 {
        habitat = mix(vec3(0.025, 0.035, 0.065), vec3(0.08, 0.40, 0.38), food);
    }
    if u.dimensions.z > 1.5 {
        habitat = mix(vec3(0.025, 0.025, 0.06), vec3(0.48, 0.08, 0.27), hazard);
    }
    rgb += domain * habitat;
    rgb += exp(-max(0.0, abs(domain_distance) - 0.0007) * 1150.0) * vec3(0.24, 0.13, 0.36);
    let stars = hash(floor(point.uv * vec2(162.0, 98.0)));
    let pin = 1.0 - smoothstep(0.02, 0.10, length(fract(point.uv * vec2(162.0, 98.0)) - vec2(0.5)));
    rgb += (1.0 - domain) * pin * smoothstep(0.96, 1.0, stars) * vec3(0.26, 0.19, 0.39);
    // Palette above is specified in display space. Render targets can differ by backend.
    let display = clamp(rgb, vec3(0.0), vec3(1.0));
    return vec4(select(display, pow(display, vec3(2.2)), u.scene.w > 0.5), 1.0);
}

struct Fit {
    video_aspect: f32,
    screen_aspect: f32,
    brightness: f32,
    _padding: f32,
};
@group(0) @binding(0) var<uniform> fit: Fit;
@group(0) @binding(1) var video_frame: texture_2d<f32>;
@group(0) @binding(2) var video_sampler: sampler;

struct Out {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_video(@builtin(vertex_index) index: u32) -> Out {
    var points = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    let point = points[index];
    var out: Out;
    out.clip = vec4<f32>(point, 0.0, 1.0);
    out.uv = vec2<f32>((point.x + 1.0) * 0.5, (1.0 - point.y) * 0.5);
    return out;
}

@fragment
fn fs_video(input: Out) -> @location(0) vec4<f32> {
    var uv = input.uv;
    // Cover the screen without stretching: crop the longer image axis.
    if fit.screen_aspect > fit.video_aspect {
        let visible = fit.video_aspect / fit.screen_aspect;
        uv.y = (uv.y - 0.5) * visible + 0.5;
    } else {
        let visible = fit.screen_aspect / fit.video_aspect;
        uv.x = (uv.x - 0.5) * visible + 0.5;
    }
    let color = textureSample(video_frame, video_sampler, uv);
    return vec4<f32>(color.rgb * fit.brightness, 1.0);
}

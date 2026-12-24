struct View { matrix: mat4x4<f32> }
@group(0) @binding(0) var<uniform> view: View;

struct Box {
    @location(0) corner: vec3<f32>,
    @location(1) size: vec3<f32>,
    @location(2) fill: vec4<f32>,
    @location(3) line: vec4<f32>,
    // How wide the line is, its dash and its gap, all in pixels; and 1 for a box without a fill.
    @location(4) style: vec4<f32>,
}

struct Seen {
    @builtin(position) at: vec4<f32>,
    @location(0) on_face: vec2<f32>,
    @location(1) @interpolate(flat) face_size: vec2<f32>,
    @location(2) @interpolate(flat) fill: vec4<f32>,
    @location(3) @interpolate(flat) line: vec4<f32>,
    @location(4) @interpolate(flat) style: vec4<f32>,
}

@vertex
fn box_corner(@builtin(vertex_index) index: u32, box: Box) -> Seen {
    // The three faces that can be seen from in front, above and the right: top, front, right side.
    var quad = array(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0));
    let uv = quad[index % 6u];
    let face = index / 6u;
    var place = vec3(uv.x, uv.y, 1.0);
    var size = box.size.xy;
    var shade = 1.0;
    if face == 1u {
        place = vec3(uv.x, 1.0, uv.y);
        size = box.size.xz;
        shade = 0.74;
    } else if face == 2u {
        place = vec3(1.0, uv.x, uv.y);
        size = box.size.yz;
        shade = 0.58;
    }
    var seen: Seen;
    seen.at = view.matrix * vec4(box.corner + place * box.size, 1.0);
    seen.on_face = uv * size;
    seen.face_size = size;
    seen.fill = vec4(box.fill.rgb * shade, box.fill.a);
    seen.line = box.line;
    // A filled Block has its outline on top only.
    seen.style = box.style;
    if face > 0u && box.style.w == 0.0 { seen.style.x = 0.0; }
    return seen;
}

@fragment
fn box_colour(seen: Seen) -> @location(0) vec4<f32> {
    let pixel = max(fwidth(seen.on_face), vec2(1e-6));
    let to_edge = min(seen.on_face, seen.face_size - seen.on_face) / pixel;
    // The edge that is nearer, and how far along it this is.
    let along = select(seen.on_face.x / pixel.x, seen.on_face.y / pixel.y, to_edge.x < to_edge.y);
    let period = seen.style.y + seen.style.z;
    let in_dash = period == 0.0 || along % period < seen.style.y;
    let on_line = min(to_edge.x, to_edge.y) < seen.style.x && in_dash;
    if on_line { return seen.line; }
    if seen.style.w == 1.0 { discard; }
    return seen.fill;
}

@group(0) @binding(0) var picture: texture_2d<f32>;

@vertex
fn pane_corner(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(f32(index & 1u) * 4.0 - 1.0, f32(index >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

struct Pane { corner: vec2<f32> }
@group(0) @binding(1) var<uniform> pane: Pane;

@fragment
fn pane_colour(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(picture, vec2<i32>(at.xy - pane.corner), 0);
}

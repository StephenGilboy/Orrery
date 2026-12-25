struct View {
    matrix: mat4x4<f32>,
    // Where the eye is along a row and across the rows, and two numbers that only fill the space.
    eye: vec4<f32>,
}
@group(0) @binding(0) var<uniform> view: View;

struct Box {
    @location(0) corner: vec3<f32>,
    @location(1) size: vec3<f32>,
    @location(2) fill: vec4<f32>,
    @location(3) line: vec4<f32>,
    // How wide the line is, its dash and its gap, and how wide the ring around it, in pixels.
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

// The three faces that can be seen: the top, and of the others the two towards the eye.
@vertex
fn box_corner(@builtin(vertex_index) index: u32, box: Box) -> Seen {
    var quad = array(vec2(0.0, 0.0), vec2(1.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 0.0), vec2(1.0, 1.0), vec2(0.0, 1.0));
    let uv = quad[index % 6u];
    let face = index / 6u;
    var place = vec3(uv.x, uv.y, 1.0);
    var size = box.size.xy;
    var shade = 1.0;
    if face == 1u {
        let front = select(0.0, 1.0, view.eye.y > box.corner.y + box.size.y / 2.0);
        place = vec3(uv.x, front, uv.y);
        size = box.size.xz;
        shade = 0.74;
    } else if face == 2u {
        let right = select(0.0, 1.0, view.eye.x > box.corner.x + box.size.x / 2.0);
        place = vec3(right, uv.x, uv.y);
        size = box.size.yz;
        shade = 0.58;
    }
    var seen: Seen;
    seen.at = view.matrix * vec4(box.corner + place * box.size, 1.0);
    seen.on_face = uv * size;
    seen.face_size = size;
    seen.fill = vec4(box.fill.rgb * shade, box.fill.a);
    seen.line = box.line;
    seen.style = box.style;
    // Only the top has the ring that says it is selected.
    if face > 0u { seen.style.w = 0.0; }
    // A Block with a fill has its outline on the top only.
    if face > 0u && box.fill.a > 0.0 { seen.style.x = 0.0; }
    return seen;
}

@fragment
fn box_colour(seen: Seen) -> @location(0) vec4<f32> {
    let pixel = fwidth(seen.on_face);
    let to_edge = min(seen.on_face, seen.face_size - seen.on_face) / pixel;
    let nearest = min(to_edge.x, to_edge.y);
    // How far along the nearer edge this is.
    let along = select(seen.on_face.x / pixel.x, seen.on_face.y / pixel.y, to_edge.x < to_edge.y);
    let period = seen.style.y + seen.style.z;
    let in_dash = period == 0.0 || along % period < seen.style.y;
    // On a top only a few pixels deep the lines would leave nothing of the fill.
    let size = seen.face_size / pixel;
    let room = select(1e6, 0.25 * min(size.x, size.y), seen.fill.a > 0.0);
    // But the ring that says it is selected always shows.
    let ring = min(seen.style.w, max(0.5 * room, 1.0));
    if ring > 0.0 && nearest < ring { return vec4(1.0); }
    if nearest < ring + min(seen.style.x, room - ring) && in_dash { return seen.line; }
    if seen.fill.a == 0.0 { discard; }
    return seen.fill;
}

@group(0) @binding(0) var picture: texture_2d<f32>;
struct Pane { corner: vec2<f32> }
@group(0) @binding(1) var<uniform> pane: Pane;

@vertex
fn pane_corner(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    return vec4(f32(index & 1u) * 4.0 - 1.0, f32(index >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

@fragment
fn pane_colour(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(picture, vec2<i32>(at.xy - pane.corner), 0);
}

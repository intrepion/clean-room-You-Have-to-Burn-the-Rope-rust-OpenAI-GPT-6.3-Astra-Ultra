struct Vertex {
    @builtin(position) clip: vec4f,
    @location(0) uv: vec2f,
}

// One oversized triangle covers the viewport without a shared edge.
@vertex fn vertex(@builtin(vertex_index) i: u32) -> Vertex {
    let uv = array(vec2f(0, 0), vec2f(2, 0), vec2f(0, 2))[i];
    return Vertex(vec4f(uv * vec2f(2, -2) + vec2f(-1, 1), 0, 1), uv);
}

@group(0) @binding(0) var pixels: texture_2d<f32>;

@fragment fn fragment(v: Vertex) -> @location(0) vec4f {
    return textureLoad(pixels, vec2i(v.uv * vec2f(textureDimensions(pixels))), 0);
}

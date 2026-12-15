#include <metal_stdlib>
using namespace metal;

struct Vertex {
    float4 position [[position]];
    float2 uv;
};

vertex Vertex bellwakeVertex(uint i [[vertex_id]]) {
    float2 uv = float2(float(i & 1), float(i >> 1));
    return {float4(uv * float2(2, -2) + float2(-1, 1), 0, 1), uv};
}

fragment half4 sampleScene(Vertex source [[stage_in]], texture2d<half> scene [[texture(0)]]) {
    constexpr sampler pixel(coord::normalized, filter::nearest, address::clamp_to_edge);
    return scene.sample(pixel, source.uv);
}

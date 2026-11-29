struct VSInput {
    float3 inPos;
    float3 inColor;
    float2 inTexCoord;
};

struct CameraUbo {
    float4x4 view;
    float4x4 proj;
    float2 renderExtent;
};

struct MeshUbo {
    float4x4 model;
};

[[vk::binding(0, 0)]] ConstantBuffer<CameraUbo> camera;
[[vk::binding(0, 1)]] ConstantBuffer<MeshUbo> meshUbo;
[[vk::binding(1, 1)]] Sampler2D texture;

struct VSOutput
{
    float4 pos : SV_Position;
    float3 fragColor;
    float2 fragTexCoord;
};

[shader("vertex")]
VSOutput vertMain(VSInput input) {
    VSOutput output;
    output.pos = mul(camera.proj, mul(camera.view, mul(meshUbo.model, float4(input.inPos, 1.0))));
    output.fragColor = input.inColor;
    output.fragTexCoord = input.inTexCoord;
    return output;
}

[shader("fragment")]
float4 fragMain(VSOutput vertIn) : SV_TARGET {
   return texture.Sample(vertIn.fragTexCoord);
}

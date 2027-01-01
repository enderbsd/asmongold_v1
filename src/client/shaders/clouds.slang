// Analytic, moving boundary layer. March only the part of the view ray inside it.
import terrain_noise;
static const float PI = 3.14159265;

// From Hexsaga 4680e334, render/shaders/shading/clouds.slang.
float hg_phase(float cos_theta, float g)
{
    float g2 = g * g;
    float denom = 1.0 + g2 - 2.0 * g * cos_theta;
    return (1.0 - g2) / (4.0 * PI * denom * sqrt(max(denom, 1e-4)));
}

float cloud_phase(float mu)
{
    return 0.22 / (4.0 * PI) + 0.335 * hg_phase(mu, 0.64) + 0.043 * hg_phase(mu, 0.89) + 0.13 * hg_phase(mu, -0.28);
}

float layer(float3 p)
{
    float h = saturate((p.y - 1600.0) / 720.0);
    float2 coord = p.xz * 0.00115 + h * float2(0.09, 0.027);
    coord += 0.26 * float2(field(coord * 2.2 + h), field(coord * 2.3 - h));
    // Rotate octaves so the billows do not follow a square grid.
    float coverage = field(coord) * 0.46;
    coord = float2(coord.x * 1.63 - coord.y * 1.4, coord.x * 1.4 + coord.y * 1.63);
    coverage += field(coord) * 0.23 + field(coord * 2.35 + h * 0.3) * 0.14;
    coverage += field(coord * 5.9) * 0.09 + field(coord * 12.8) * 0.05 + field(coord * 29.0) * 0.03;
    float profile = 4.0 * h * (1.0 - h);
    return saturate(5.5 * (coverage - 0.735 + 0.16 * profile)) * profile;
}

export float4 cloudLight(float3 eye, float3 ray, float3 sun, float time, float jitter)
{
    float slope = max(abs(ray.y), 0.001);
    float first = ray.y > 0.0 ? 1600.0 - eye.y : eye.y - 2320.0;
    float start = max(0.0, first / slope);
    float end = min(26000.0, (first + 720.0) / slope);
    if (start >= end) return float4(0.0);
    float ds = (end - start) / 12.0;
    // Distribute the sample planes across pixels and TAA history to avoid
    // visible slices along cloud edges at oblique viewing angles.
    float3 p = eye + ray * (start + jitter * ds);
    p.xz -= float2(8.0, 2.6) * time;
    float phase = 4.0 * PI * cloud_phase(dot(sun, ray));
    float trans = 1.0;
    float3 scattered = float3(0.0);
    for (int i = 0; i < 12; ++i)
    {
        float density = layer(p);
        if (density > 0.001)
        {
            float occlusion = exp(-3.0 * layer(p + sun * 180.0));
            float light = occlusion * (0.63 + 0.34 * phase);
            float3 illumination = float3(0.31, 0.42, 0.56) + light * float3(1.0, 0.93, 0.81);
            float pass = exp(-density * ds * 0.007);
            scattered += trans * (1.0 - pass) * illumination;
            trans *= pass;
            if (trans < 0.005) break;
        }
        p += ds * ray;
    }
    float alpha = 1.0 - trans;
    float haze = smoothstep(4500.0, 24500.0, start);
    return float4(scattered / max(alpha, 0.0001), alpha * (1.0 - haze));
}

// A narrow pressure core unravels into softer, separated strands downstream.
import terrain_noise;

// uv = transverse coordinate (-1..1), fractional distance from shoulder.
// flow = advected distance in metres, opacity, turbulence, lateral seed.
export float4 condensation(float2 uv, float4 flow, float3 ray, float3 sun,
                           float crossPixel, float alongPixel)
{
    float age = uv.y;
    float2 p = float2(flow.x, flow.w);
    float swell = field(p * float2(1.8, 1.0)) - 0.5;
    float eddy = field(p * float2(5.1, 1.0) + uv.x * 0.6) - 0.5;
    float resolve = 1.0 - smoothstep(0.025, 0.095, alongPixel);
    float fine = (field(float2(p.x * 12.0, p.y + uv.x * 2.6)) - 0.5) * resolve;
    float drift = flow.z * (0.16 + 0.76 * smoothstep(0.0, 0.60, age));
    float offset = drift * (swell + 0.42 * eddy + 0.17 * fine);
    float x = uv.x - offset;
    // Integrate over the pixel footprint as the ribbon becomes subpixel.
    float variance = 0.060 + 0.14 * age;
    float filtered = variance + crossPixel * crossPixel * 0.16;
    float core = exp(-x * x / filtered) * sqrt(variance / filtered);
    float veil = exp(-3.8 * x * x);
    float profile = (0.70 * core + 0.30 * veil) * (1.0 - smoothstep(0.68, 1.0, abs(uv.x)));
    float gaps = smoothstep(-0.47, 0.11, 0.52 * swell + eddy + fine * 0.6 + 0.26 - age * 0.43);
    float fray = smoothstep(0.015, 0.45, age);
    float density = profile * lerp(1.0, gaps, fray) * (0.87 + 0.26 * swell);
    float envelope = smoothstep(0.0, 0.055, age) * (1.0 - smoothstep(0.05, 0.94, age));
    float distance = length(ray);
    float forward = saturate(dot(ray / max(distance, 0.001), sun));
    float glint = forward * forward * forward * forward;
    float3 silver = lerp(float3(0.68, 0.79, 0.88), float3(1.0, 0.98, 0.94), glint);
    return float4(silver, density * envelope * flow.y * smoothstep(0.50, 1.55, distance));
}

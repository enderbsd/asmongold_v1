public float noise(float2 p)
{
    float3 v = frac(p.xyx * float3(0.1031, 0.1030, 0.0973));
    v += dot(v, v.yzx + 33.33);
    return frac((v.x + v.y) * v.z);
}

public float field(float2 p)
{
    float2 i = floor(p);
    float2 f = smoothstep(0.0, 1.0, frac(p));
    return lerp(lerp(noise(i), noise(i + float2(1,0)), f.x),
                lerp(noise(i + float2(0,1)), noise(i + 1.0), f.x), f.y);
}

// Linear-light inputs to Bevy's forward PBR pass. UV1 is constant across each wall.
import optics;
import terrain_noise;
import sampling;

struct Finish
{
    float3 albedo;
    float roughness;
    float metal;
    float specular;
    float3 glow;
    float3 direction;
};

// Analytic coverage of repeating edges. Fine features fade before the pixel
// footprint exceeds a bay, including when looking along a wall at a grazing angle.
float band(float d, float limit, float width)
{
    return 1.0 - smoothstep(limit - width, limit + width, d);
}

export Finish citySurface(float2 uv, float2 info, float3 tint, float3 world,
                          float3 normal, float3 view, float2 footprint, float pixel, float time)
{
    Finish s = {tint, 0.88, 0.0, 0.45, float3(0.0), normal};
    uint style = uint(round(info.x));
    if (style == 11u)
    {
        // Slopes of crossing wave trains in world space. Fade short waves
        // below their Nyquist limit as the camera climbs.
        float2 pos = world.xz;
        float chop = 1.0 - smoothstep(0.1, 0.7, pixel);
        float swell = 1.0 - smoothstep(0.8, 4.0, pixel);
        float phase = 2.3 * field(pos * 0.12 + time * 0.08);
        float2 slope = float2(0.075, 0.021) * cos(dot(pos, float2(0.84,0.26)) + phase - 2.8*time);
        slope += float2(-0.018, 0.059) * cos(dot(pos, float2(-0.38,1.26)) + 3.4*time);
        slope *= swell;
        slope += 0.085 * chop * sin(pos.yx * float2(6.2, 9.3) + phase + time * float2(5.3, -6.8));
        s.direction = normalize(float3(slope.x, 1.0, slope.y));
        s.roughness = 0.135 + 0.13 * (1.0 - chop);
        s.specular = sqrt(reflectance(1.333) / 0.16);
        return s;
    }
    if (style >= 8u)
    {
        float2 pos = world.xz;
        float detail = 1.0 - smoothstep(0.03, 0.22, pixel);
        float grain = (noise(floor(pos * 95.0)) - 0.5) * detail;
        float patch = field(pos * 0.32) - 0.5;
        float stain = field(pos * 0.067) - 0.5;
        if (style == 12u)
        {
            float2 line = abs(frac(pos / 1.65) - 0.5);
            float joint = band(min(line.x, line.y), 0.006, 0.002 + pixel * 0.35);
            float paving = (world.y < 0.15 && normal.y > 0.8) ? 1.0 : 0.0;
            s.albedo *= 0.92 + 0.19 * patch + 0.18 * grain - 0.45 * joint * detail * paving;
            s.roughness = lerp(0.55, 0.90, paving);
        }
        else if (style == 8u)
        {
            // Roof membrane, expansion joints and uneven weathering.
            float2 seam = abs(frac(pos / float2(2.0, 6.0)) - 0.5);
            float joint = band(min(seam.x, seam.y), 0.009, 0.004 + pixel * 0.25);
            s.albedo *= (0.48 + patch * 0.18 + grain * 0.12 - joint * detail * 0.12);
            s.roughness = 0.79 + stain * 0.24;
        }
        else if (style == 9u)
        {
            s.albedo *= 0.85 + stain * 0.26 + patch * 0.14 + grain * 0.45;
            s.roughness = 0.81 + patch * 0.20;
        }
        else
        {
            // Lawn with broad mowing stripes and smaller patches of straw.
            float mow = sin(dot(pos, float2(1.36, 0.72))) * (1.0 - smoothstep(0.6, 3.0, pixel));
            float blades = field(pos * float2(19.0, 7.0)) - 0.5;
            s.albedo = lerp(tint, float3(0.21, 0.18, 0.064), saturate(stain + patch * 0.45));
            s.albedo *= 0.91 + 0.075 * mow + 0.36 * patch + 0.58 * grain + 0.44 * blades * detail;
        }
        return s;
    }

    uint stream = uint(round(info.y));
    uint2 cell = uint2(floor(max(uv, 0.0)));
    float2 variation = random_pair(cell.x + cell.y * 4099u, 0u, stream);
    float2 q = frac(uv) - 0.5;
    float2 d = abs(q);
    float2 aa = max(footprint * 0.55, 0.0004);
    float near = 1.0 - smoothstep(0.14, 0.65, max(aa.x, aa.y));
    bool storefront = cell.y == 0u;
    bool curtain = style >= 6u;
    bool brick = style <= 1u;
    float2 opening = curtain ? float2(0.486, 0.442) :
                     (brick ? float2(0.258, 0.318) :
                     (style < 4u ? float2(0.312, 0.37) : float2(0.445, 0.29)));
    if (storefront) opening = float2(0.445, 0.43);
    float pane = band(d.x, opening.x, aa.x) * band(d.y, opening.y, aa.y);
    float frame = band(d.x, opening.x + 0.022, aa.x) * band(d.y, opening.y + 0.021, aa.y);
    float mullion = band(d.x, 0.009, aa.x) + band(abs(q.y - 0.16), 0.009, aa.y);
    float glazing = saturate(pane - mullion);
    float trim = saturate(frame - glazing);
    float3 masonry = tint * (brick ? 0.36 : 0.60);
    if (brick)
    {
        float2 course = uv * float2(14.0, 43.0);
        course.x += frac(floor(course.y) * 0.5);
        float2 mortar = abs(frac(course) - 0.5);
        float joint = smoothstep(0.425, 0.49, max(mortar.x, mortar.y));
        masonry *= 1.0 + (joint * 0.36 + noise(floor(course)) * 0.22 - 0.15) *
                         (1.0 - smoothstep(0.01, 0.05, footprint.y));
    }
    float ledge = band(abs(q.y + opening.y + 0.032), 0.015, aa.y);
    masonry *= 0.94 + 0.12 * field(world.xz * 0.08 + world.y * 0.012) + 0.25 * ledge;
    float3 metal = curtain ? float3(0.16, 0.19, 0.21) : float3(0.065, 0.067, 0.070);
    float3 wall = lerp(masonry, metal, trim);

    // Recessed room backs move behind the fixed frame. Individual blinds catch
    // diffuse daylight at different heights; occupied rooms emit warm light.
    float3 tangent = cross(float3(0,1,0), normal);
    float2 room = q - float2(dot(view, tangent), view.y) * 0.37 / max(dot(view, normal), 0.15);
    float back = band(max(abs(room.x), abs(room.y)), 0.49, aa.x + aa.y);
    float blind = smoothstep(0.42 - variation.x * 0.66, 0.46 - variation.x * 0.66, q.y);
    float3 glass = curtain ? float3(0.025, 0.065, 0.092) : float3(0.024, 0.038, 0.052);
    glass *= 0.54 + 0.7 * variation.y + 0.32 * back;
    glass += float3(0.094, 0.085, 0.070) * blind * back;
    float occupied = smoothstep(0.925, 0.97, variation.y);
    s.glow = float3(0.30, 0.19, 0.086) * occupied * glazing * back * near;
    float average = opening.x * opening.y * 3.8;
    s.albedo = lerp(lerp(masonry, float3(0.05, 0.075, 0.095), average), lerp(wall, glass, glazing), near);
    float glassWeight = lerp(average, glazing, near);
    s.roughness = lerp(0.84, 0.15 + 0.095 * variation.x, glassWeight);
    s.metal = trim * 0.68 * near;
    // Bevy encodes dielectric F0 as 0.16 * reflectance squared.
    s.specular = lerp(0.39, sqrt(reflectance(curtain ? 1.72 : 1.52) / 0.16), glassWeight);
    return s;
}

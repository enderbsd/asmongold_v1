// Linear-light PBR surface shader for Manhattan architecture, interiors, water, asphalt, and parks.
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

// True 3D ray-box interior mapping (Spider-Man / MSFS technique): casts the view ray
// into a recessed office/apartment/storefront room behind the glass pane.
void interior_room(
    float2 q,
    float2 opening,
    float2 variation,
    float3 view,
    float3 tangent,
    float3 normal,
    bool storefront,
    bool curtain,
    out float3 roomAlbedo,
    out float3 roomGlow)
{
    float3 up = float3(0.0, 1.0, 0.0);
    // Ray traveling from the window surface into the room (-view).
    float3 ray = float3(dot(-view, tangent), dot(-view, up), dot(view, normal));
    float2 local = q / max(opening * 2.0, float2(0.08));
    float depth = storefront ? 1.55 : (0.72 + 0.58 * variation.x);

    float tx = (ray.x > 0.0 ? (0.5 - local.x) : (-0.5 - local.x)) /
               (abs(ray.x) > 1e-4 ? ray.x : 1e-4);
    float ty = (ray.y > 0.0 ? (0.5 - local.y) : (-0.5 - local.y)) /
               (abs(ray.y) > 1e-4 ? ray.y : 1e-4);
    float tz = depth / max(ray.z, 0.08);
    float t = min(tz, min(tx, ty));
    float3 hit = float3(local, 0.0) + ray * t;

    float depthAO = exp(-hit.z * 0.82);
    float edgeAO = 0.65 + 0.35 * saturate(1.0 - 1.45 * max(abs(hit.x), abs(hit.y)));
    float warmBias = variation.y;
    float3 wallTint = lerp(float3(0.095, 0.105, 0.118), float3(0.135, 0.122, 0.102), warmBias);
    float occupied = storefront ? smoothstep(0.25, 0.72, variation.y) : smoothstep(0.84, 0.96, variation.y);
    float3 lightColor = storefront
        ? float3(0.55, 0.42, 0.24)
        : lerp(float3(0.36, 0.38, 0.42), float3(0.48, 0.32, 0.15), variation.x);

    roomGlow = float3(0.0);
    if (ty <= tx && ty <= tz)
    {
        if (ray.y > 0.0)
        {
            // Ceiling with acoustic tile grid and recessed linear office light fixtures.
            float2 grid = abs(frac(float2(hit.x * 3.0, hit.z * 2.2)) - 0.5);
            float tileSeam = smoothstep(0.44, 0.49, max(grid.x, grid.y));
            float lamp = smoothstep(0.28, 0.20, abs(hit.x)) *
                         smoothstep(0.16, 0.09, abs(frac(hit.z * 1.85) - 0.5));
            roomAlbedo = wallTint * (1.12 - 0.18 * tileSeam) * depthAO;
            float fixtureBoost = curtain ? 0.55 : 0.30;
            roomGlow = lightColor * lamp * (fixtureBoost * 0.42 + occupied * 1.35) * depthAO;
        }
        else
        {
            // Floor with darker carpet/timber bounce and subtle furniture massing.
            float desk = smoothstep(0.35, 0.45, noise(floor(float2(hit.x * 4.0, hit.z * 3.0) + variation * 17.0)));
            roomAlbedo = float3(0.052, 0.048, 0.045) * (0.78 + 0.38 * desk) * depthAO;
            roomGlow = lightColor * occupied * 0.18 * depthAO;
        }
    }
    else if (tx <= tz)
    {
        // Left / right interior partition walls.
        float bandMid = smoothstep(0.08, 0.12, abs(hit.y + 0.05));
        roomAlbedo = wallTint * (0.78 + 0.22 * bandMid) * depthAO * edgeAO;
        roomGlow = lightColor * occupied * 0.36 * depthAO;
    }
    else
    {
        // Back wall with subtle architectural partition / shelving / warm interior spill.
        float col = smoothstep(0.36, 0.44, abs(frac(hit.x * 2.0 + variation.x) - 0.5));
        roomAlbedo = wallTint * (0.86 - 0.22 * col) * depthAO * edgeAO;
        roomGlow = lightColor * occupied * 0.52 * depthAO;
    }

    // Partially lowered horizontal Venetian blinds near the top of office/apartment panes.
    float blindDrop = 0.46 - variation.x * (storefront ? 0.12 : 0.62);
    float blind = smoothstep(blindDrop - 0.03, blindDrop + 0.03, q.y);
    float slats = 0.84 + 0.16 * sin(q.y * 120.0);
    float3 blindColor = float3(0.16, 0.155, 0.145) * slats;
    roomAlbedo = lerp(roomAlbedo, blindColor, blind * 0.82);
    roomGlow *= 1.0 - blind * 0.68;
}

export Finish citySurface(float2 uv, float2 info, float3 tint, float3 world,
                          float3 normal, float3 view, float2 footprint, float pixel, float time)
{
    Finish s = {tint, 0.88, 0.0, 0.45, float3(0.0), normal};
    uint style = uint(round(info.x));
    if (style == 11u)
    {
        // Crossing wave trains on Hudson / East River. Fade short waves below Nyquist.
        float2 pos = world.xz;
        float chop = 1.0 - smoothstep(0.1, 0.7, pixel);
        float swell = 1.0 - smoothstep(0.8, 4.0, pixel);
        float phase = 2.3 * field(pos * 0.12 + time * 0.08);
        float2 slope = float2(0.075, 0.021) * cos(dot(pos, float2(0.84, 0.26)) + phase - 2.8 * time);
        slope += float2(-0.018, 0.059) * cos(dot(pos, float2(-0.38, 1.26)) + 3.4 * time);
        slope *= swell;
        slope += 0.085 * chop * sin(pos.yx * float2(6.2, 9.3) + phase + time * float2(5.3, -6.8));
        s.direction = normalize(float3(slope.x, 1.0, slope.y));
        s.roughness = 0.11 + 0.12 * (1.0 - chop);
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
            s.roughness = lerp(0.50, 0.88, paving);
            // Subtle sidewalk/stone micro-grain normal.
            float2 bump = float2(field(pos * 4.5 + 1.3) - 0.5, field(pos * 4.5 + 7.1) - 0.5) * 0.04 * detail;
            s.direction = normalize(normal + float3(bump.x, 0.0, bump.y));
        }
        else if (style == 8u)
        {
            // Roof tar/EPDM membrane, gravel seams and uneven weathering.
            float2 seam = abs(frac(pos / float2(2.0, 6.0)) - 0.5);
            float joint = band(min(seam.x, seam.y), 0.009, 0.004 + pixel * 0.25);
            s.albedo *= (0.48 + patch * 0.18 + grain * 0.12 - joint * detail * 0.14);
            s.roughness = 0.78 + stain * 0.22;
        }
        else if (style == 9u)
        {
            // Manhattan-grid (~29 deg) subtle asphalt wear, tire tracks, and aggregate grain.
            float2 mgrid = float2(pos.x * 0.8746 - pos.y * 0.4848, pos.x * 0.4848 + pos.y * 0.8746);
            float track = sin(mgrid.x * 1.85) * sin(mgrid.x * 1.85);
            float laneFade = 1.0 - smoothstep(0.15, 1.2, pixel);
            float damp = smoothstep(0.12, 0.42, stain);
            s.albedo *= 0.84 + stain * 0.24 + patch * 0.14 + grain * 0.42 - 0.08 * track * laneFade;
            s.roughness = lerp(0.82 + patch * 0.18, 0.44, damp * 0.45);
        }
        else
        {
            // Park lawn with broad mowing stripes and smaller grass blades.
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
    float crisp = 1.0 - smoothstep(0.05, 0.32, max(aa.x, aa.y));

    bool storefront = cell.y == 0u;
    bool curtain = style >= 6u;
    bool brick = style <= 1u;
    bool limestone = style == 2u || style == 3u;
    float2 opening = curtain ? float2(0.478, 0.436) :
                     (brick ? float2(0.258, 0.318) :
                     (limestone ? float2(0.315, 0.368) : float2(0.438, 0.295)));
    if (storefront) opening = float2(0.445, 0.43);

    float pane = band(d.x, opening.x, aa.x) * band(d.y, opening.y, aa.y);
    float frame = band(d.x, opening.x + 0.024, aa.x) * band(d.y, opening.y + 0.023, aa.y);
    float vMullion = band(d.x, 0.010, aa.x);
    float hTransom = band(abs(q.y - 0.16), 0.010, aa.y);
    float mullion = saturate(vMullion + hTransom);
    float glazing = saturate(pane - mullion);
    float trim = saturate(frame - glazing);

    // Wall tangent basis: T runs along +U horizontally, up is +Y.
    float3 up = float3(0.0, 1.0, 0.0);
    float3 tangent = normalize(cross(up, normal));

    // Architectural masonry base, ashlar/brick courses, and urban canyon weathering.
    float3 masonry = tint * (brick ? 0.36 : 0.58);
    float2 masonrySlope = float2(0.0);
    if (brick)
    {
        float2 course = uv * float2(14.0, 43.0);
        course.x += frac(floor(course.y) * 0.5);
        float2 mortar = frac(course) - 0.5;
        float2 am = abs(mortar);
        float brickVis = 1.0 - smoothstep(0.01, 0.055, footprint.y);
        float joint = smoothstep(0.42, 0.49, max(am.x, am.y));
        masonry *= 1.0 + (joint * 0.34 + noise(floor(course)) * 0.24 - 0.15) * brickVis;
        masonrySlope += float2(sign(mortar.x) * smoothstep(0.40, 0.48, am.x),
                               sign(mortar.y) * smoothstep(0.40, 0.48, am.y)) * (-0.28 * brickVis);
    }
    else if (limestone)
    {
        // Coursed limestone / Art Deco ashlar blocks.
        float2 ashlar = uv * float2(3.0, 5.0);
        ashlar.x += frac(floor(ashlar.y) * 0.5);
        float2 seam = frac(ashlar) - 0.5;
        float2 as = abs(seam);
        float stoneVis = 1.0 - smoothstep(0.04, 0.18, footprint.y);
        float joint = smoothstep(0.46, 0.495, max(as.x, as.y));
        masonry *= 1.0 + (-joint * 0.16 + (noise(floor(ashlar)) - 0.5) * 0.10) * stoneVis;
        masonrySlope += float2(sign(seam.x) * smoothstep(0.45, 0.495, as.x),
                               sign(seam.y) * smoothstep(0.45, 0.495, as.y)) * (-0.18 * stoneVis);
    }

    // Ground-floor dark polished granite lobby base & vertical canyon weathering streaks.
    if (storefront && !curtain)
    {
        masonry = lerp(masonry, masonry * 0.48 + float3(0.025, 0.026, 0.028), 0.72);
    }
    float canyonAO = 0.76 + 0.24 * smoothstep(0.0, 26.0, world.y);
    float streak = field(float2(dot(world.xz, tangent.xz) * 0.45, world.y * 0.045)) - 0.5;
    float ledge = band(abs(q.y + opening.y + 0.034), 0.016, aa.y);
    masonry *= canyonAO * (0.93 + 0.14 * field(world.xz * 0.07 + world.y * 0.014) + 0.08 * streak + 0.22 * ledge);

    float3 metal = curtain ? float3(0.14, 0.17, 0.20) : float3(0.055, 0.058, 0.062);
    float3 wall = lerp(masonry, metal, trim);

    // Architectural bevel normals: recessed jambs, sunlit stone sills, shadowed lintels, mullions.
    float jambMask = band(abs(d.x - opening.x), 0.026, aa.x) * band(d.y, opening.y + 0.025, aa.y);
    float lintelMask = band(abs(q.y - opening.y), 0.024, aa.y) * band(d.x, opening.x + 0.025, aa.x);
    float sillMask = band(abs(q.y + opening.y + 0.020), 0.028, aa.y) * band(d.x, opening.x + 0.032, aa.x);
    float2 wallSlope = masonrySlope * (1.0 - pane)
        + float2(-sign(q.x) * 0.44 * jambMask, 0.56 * sillMask - 0.48 * lintelMask) * crisp
        + float2(sign(q.x) * 0.24 * vMullion, sign(q.y - 0.16) * 0.24 * hTransom) * pane * crisp;

    // Subtle per-pane glass "oil-canning" tilt + pillow curvature so every pane reflects uniquely.
    float2 paneTilt = (variation - 0.5) * float2(0.044, 0.028)
        + (q / max(opening, float2(0.12))) * float2(0.022, 0.016);
    float2 glassSlope = paneTilt * (0.35 + 0.65 * near);
    float2 totalSlope = lerp(wallSlope, glassSlope, glazing);
    s.direction = normalize(normal + tangent * totalSlope.x + up * totalSlope.y);

    // 3D ray-box interior room behind the glazing.
    float3 roomAlbedo;
    float3 roomGlow;
    interior_room(q, opening, variation, view, tangent, normal, storefront, curtain, roomAlbedo, roomGlow);

    float3 glassTint = curtain ? float3(0.022, 0.058, 0.088) : float3(0.018, 0.030, 0.044);
    float ndotv = saturate(dot(s.direction, view));
    float fresnel = pow(1.0 - ndotv, 4.0);
    // Straight-on view reveals deep 3D interiors; grazing view transitions to crisp sky/SSR glass.
    float3 glass = lerp(roomAlbedo * (0.85 + 0.35 * (1.0 - fresnel)) + glassTint * 0.45, glassTint, fresnel * 0.65);

    s.glow = roomGlow * glazing * near;
    float average = opening.x * opening.y * 3.8;
    float3 farTint = lerp(masonry, glassTint * 1.65, average);
    s.albedo = lerp(farTint, lerp(wall, glass, glazing), near);
    float glassWeight = lerp(average, glazing, near);
    float masonryRough = (storefront && !curtain) ? 0.42 : (brick ? 0.88 : 0.80);
    s.roughness = lerp(masonryRough, (curtain ? 0.075 : 0.11) + 0.065 * variation.x, glassWeight);
    s.metal = trim * (curtain ? 0.82 : 0.62) * near;
    // High dielectric reflectance on curtain-wall architectural coated glass drives crisp SSR & sky IBL.
    s.specular = lerp(0.38, sqrt(reflectance(curtain ? 1.82 : 1.56) / 0.16), glassWeight);
    return s;
}

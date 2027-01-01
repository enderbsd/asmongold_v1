// Linear-light PBR surface shader for Manhattan architecture, interiors, bare metals, water, asphalt, and parks.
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

// Triplanar-style 2D surface coordinates so vertical trim/detail faces never smear world.xz into stripes.
float2 surface_coords(float3 world, float3 normal, out float3 uAxis, out float3 vAxis)
{
    if (abs(normal.y) > 0.55)
    {
        uAxis = float3(1.0, 0.0, 0.0);
        vAxis = float3(0.0, 0.0, 1.0);
        return world.xz;
    }
    uAxis = normalize(cross(float3(0.0, 1.0, 0.0), normal));
    vAxis = float3(0.0, 1.0, 0.0);
    return float2(dot(world.xz, uAxis.xz), world.y);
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

    float depthAO = exp(-hit.z * 0.92);
    float edgeAO = 0.58 + 0.42 * saturate(1.0 - 1.45 * max(abs(hit.x), abs(hit.y)));
    float warmBias = variation.y;
    float3 wallTint = lerp(float3(0.085, 0.095, 0.110), float3(0.125, 0.112, 0.092), warmBias);
    float occupied = storefront ? smoothstep(0.22, 0.68, variation.y) : smoothstep(0.78, 0.95, variation.y);
    float3 lightColor = storefront
        ? float3(0.68, 0.50, 0.28)
        : lerp(float3(0.42, 0.46, 0.52), float3(0.58, 0.38, 0.18), variation.x);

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
            float fixtureBoost = curtain ? 0.68 : 0.36;
            roomGlow = lightColor * lamp * (fixtureBoost * 0.52 + occupied * 1.55) * depthAO;
        }
        else
        {
            // Floor with darker carpet/timber bounce and subtle furniture massing.
            float desk = smoothstep(0.35, 0.45, noise(floor(float2(hit.x * 4.0, hit.z * 3.0) + variation * 17.0)));
            roomAlbedo = float3(0.044, 0.041, 0.039) * (0.76 + 0.40 * desk) * depthAO;
            roomGlow = lightColor * occupied * 0.22 * depthAO;
        }
    }
    else if (tx <= tz)
    {
        // Left / right interior partition walls.
        float bandMid = smoothstep(0.08, 0.12, abs(hit.y + 0.05));
        roomAlbedo = wallTint * (0.76 + 0.24 * bandMid) * depthAO * edgeAO;
        roomGlow = lightColor * occupied * 0.42 * depthAO;
    }
    else
    {
        // Back wall with subtle architectural partition / shelving / warm interior spill.
        float col = smoothstep(0.36, 0.44, abs(frac(hit.x * 2.0 + variation.x) - 0.5));
        roomAlbedo = wallTint * (0.84 - 0.24 * col) * depthAO * edgeAO;
        roomGlow = lightColor * occupied * 0.58 * depthAO;
    }

    // Partially lowered horizontal Venetian blinds near the top of office/apartment panes.
    float blindDrop = 0.46 - variation.x * (storefront ? 0.12 : 0.62);
    float blind = smoothstep(blindDrop - 0.03, blindDrop + 0.03, q.y);
    float slats = 0.84 + 0.16 * sin(q.y * 120.0);
    float3 blindColor = float3(0.14, 0.135, 0.128) * slats;
    roomAlbedo = lerp(roomAlbedo, blindColor, blind * 0.82);
    roomGlow *= 1.0 - blind * 0.68;
}

export Finish citySurface(float2 uv, float2 info, float3 tint, float3 world,
                          float3 normal, float3 view, float2 footprint, float pixel, float time)
{
    Finish s = {tint, 0.88, 0.0, 0.45, float3(0.0), normal};
    uint style = uint(round(info.x));
    bool surveyed = style >= 16u;
    if (surveyed) style -= 16u;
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
        float3 uAxis;
        float3 vAxis;
        float2 pos = surface_coords(world, normal, uAxis, vAxis);
        float detail = 1.0 - smoothstep(0.025, 0.20, pixel);
        float midDetail = 1.0 - smoothstep(0.12, 0.90, pixel);
        float grain = (field(pos * 28.0) - 0.5) * detail;
        float patch = field(pos * 0.34) - 0.5;
        float stain = field(pos * 0.071) - 0.5;
        if (style == 13u)
        {
            // Bare architectural metal: brushed stainless steel, anodized aluminum, galvanized zinc, steel spires.
            float baseRough = info.y > 0.05 ? info.y : 0.28;
            float brush = field(float2(pos.x * 3.5, pos.y * 42.0)) - 0.5;
            float panelX = abs(frac(pos.x / 1.8) - 0.5);
            float panelY = abs(frac(pos.y / 2.4) - 0.5);
            float seam = band(min(panelX, panelY), 0.008, 0.003 + pixel * 0.25) * midDetail;
            float dust = smoothstep(0.18, 0.48, stain + patch * 0.4);
            s.albedo *= (0.94 + 0.10 * patch + 0.05 * brush * detail - 0.20 * seam);
            s.metal = lerp(0.97, 0.84, dust * 0.45);
            s.roughness = clamp(baseRough + patch * 0.09 + brush * 0.05 * detail + dust * 0.08, 0.14, 0.50);
            float2 bump = float2(
                field(pos * 6.0 + 1.1) - 0.5,
                (field(float2(pos.x * 3.5, pos.y * 42.0) + 4.3) - 0.5) * 1.4
            ) * 0.045 * detail;
            s.direction = normalize(normal + uAxis * bump.x + vAxis * bump.y);
        }
        else if (style == 14u)
        {
            // Weathered NYC cedar water-tower wood staves.
            float stave = abs(frac(pos.x * 5.5) - 0.5);
            float seam = band(stave, 0.035, 0.015 + pixel * 0.35) * detail;
            float woodGrain = field(float2(pos.x * 18.0, pos.y * 2.2)) - 0.5;
            float ring = sin(pos.y * 4.5 + woodGrain * 6.0) * 0.5;
            s.albedo *= (0.90 + 0.18 * woodGrain + 0.08 * ring - 0.38 * seam + 0.12 * patch);
            s.roughness = clamp(0.80 + patch * 0.14 - 0.06 * woodGrain, 0.62, 0.94);
            float2 bump = float2(sign(frac(pos.x * 5.5) - 0.5) * seam * 0.22 + woodGrain * 0.06, ring * 0.03) * detail;
            s.direction = normalize(normal + uAxis * bump.x + vAxis * bump.y);
        }
        else if (style == 15u)
        {
            // Matte woven storefront canvas awnings.
            float weave = (sin(pos.x * 90.0) * sin(pos.y * 90.0)) * 0.04 * detail;
            s.albedo *= (0.94 + 0.12 * patch + weave);
            s.roughness = 0.92;
        }
        else if (style == 12u)
        {
            // Architectural stone trim (cornices, pilasters, curbs) & concrete sidewalks.
            float paving = (world.y < 0.22 && normal.y > 0.8) ? 1.0 : 0.0;
            float2 slab = frac(pos / 1.65) - 0.5;
            float2 as = abs(slab);
            float joint = band(min(as.x, as.y), 0.008, 0.003 + pixel * 0.35) * detail * paving;
            float grit = (field(pos * 14.0) - 0.5) * midDetail + grain * 0.7;
            s.albedo *= 0.93 + 0.16 * patch + 0.14 * grit - 0.42 * joint;
            s.roughness = lerp(0.76 + patch * 0.12, 0.86 + patch * 0.10, paving);
            float2 jointSlope = float2(
                sign(slab.x) * band(as.x, 0.014, 0.005 + pixel * 0.35),
                sign(slab.y) * band(as.y, 0.014, 0.005 + pixel * 0.35)
            ) * (-0.28 * detail * paving);
            float2 stoneBump = float2(
                field(pos * 9.5 + 1.7) - 0.5,
                field(pos * 9.5 + 6.3) - 0.5
            ) * 0.09 * detail;
            float2 total = jointSlope + stoneBump;
            s.direction = normalize(normal + uAxis * total.x + vAxis * total.y);
        }
        else if (style == 8u)
        {
            // Roof tar/EPDM membrane, gravel seams and uneven weathering.
            float2 seam = abs(frac(pos / float2(2.0, 6.0)) - 0.5);
            float joint = band(min(seam.x, seam.y), 0.009, 0.004 + pixel * 0.25);
            s.albedo *= (0.48 + patch * 0.18 + grain * 0.14 - joint * detail * 0.14);
            s.roughness = 0.78 + stain * 0.20;
            float2 bump = float2(field(pos * 12.0 + 2.1) - 0.5, field(pos * 12.0 + 8.4) - 0.5) * 0.08 * detail;
            s.direction = normalize(normal + uAxis * bump.x + vAxis * bump.y);
        }
        else if (style == 9u)
        {
            // Weathered NYC asphalt: multi-scale aggregate micro-normals, glossy tar cracks,
            // 29-deg Manhattan-grid tire-polished wheel tracks, and damp/oily patches.
            float2 mgrid = float2(pos.x * 0.8746 - pos.y * 0.4848, pos.x * 0.4848 + pos.y * 0.8746);
            float laneFade = 1.0 - smoothstep(0.14, 1.10, pixel);
            float track = pow(sin(mgrid.x * 1.45), 2.0) * laneFade;

            // Multi-scale aggregate normal perturbation (macro undulation + fine rolled asphalt grit).
            float eps = 0.018;
            float agg0 = field(pos * 16.0) * 0.55 + field(pos * 44.0) * 0.45;
            float aggX = field((pos + float2(eps, 0.0)) * 16.0) * 0.55 + field((pos + float2(eps, 0.0)) * 44.0) * 0.45;
            float aggY = field((pos + float2(0.0, eps)) * 16.0) * 0.55 + field((pos + float2(0.0, eps)) * 44.0) * 0.45;
            float2 microSlope = float2(agg0 - aggX, agg0 - aggY) * (1.25 * detail);
            float2 macroSlope = float2(field(pos * 0.45 + 3.1) - 0.5, field(pos * 0.45 + 9.4) - 0.5) * (0.032 * midDetail);

            // Subtle irregular tar-sealed fissures broken by orthogonal modulation (no glossy sky rings).
            float warp = field(pos * 0.31) * 1.6;
            float crackWave = abs(field(float2(mgrid.x * 0.28 + warp * 0.40, mgrid.y * 0.62 - warp * 0.28)) - 0.5);
            float crackBreak = smoothstep(0.46, 0.72, field(pos * 0.23 + 5.7));
            float crack = (1.0 - smoothstep(0.003, 0.010 + pixel * 0.05, crackWave)) * crackBreak * midDetail;

            // Subtle tire-track wear & dusty stone aggregate variation.
            float damp = smoothstep(0.28, 0.52, stain + patch * 0.28);
            float sparkle = smoothstep(0.80, 0.96, field(pos * 64.0)) * detail;

            s.albedo *= (0.90 + stain * 0.16 + patch * 0.14 + (agg0 - 0.5) * 0.24 - 0.10 * track);
            s.albedo = lerp(s.albedo, s.albedo * 0.56, crack * 0.72);
            s.albedo += float3(0.010, 0.0098, 0.0092) * sparkle;

            float baseRough = clamp(0.89 + patch * 0.09 - 0.14 * track - 0.12 * sparkle, 0.62, 0.96);
            baseRough = lerp(baseRough, 0.52, damp * 0.40);
            s.roughness = lerp(baseRough, 0.54, crack);
            s.specular = lerp(0.42, 0.46, max(damp * 0.35, crack * 0.5));
            float2 totalSlope = (microSlope + macroSlope) * (1.0 - damp * 0.30) * (1.0 - crack * 0.6);
            s.direction = normalize(normal + uAxis * totalSlope.x + vAxis * totalSlope.y);
        }
        else
        {
            // Park lawn with natural chlorophyll depth, mowing stripes, clover/straw patches, and blade micro-normals.
            float mow = sin(dot(pos, float2(1.36, 0.72))) * (1.0 - smoothstep(0.6, 3.0, pixel));
            float blades = field(pos * float2(19.0, 7.0)) - 0.5;
            s.albedo = lerp(tint, float3(0.135, 0.118, 0.042), saturate(stain * 0.85 + patch * 0.38));
            s.albedo *= 0.92 + 0.065 * mow + 0.28 * patch + 0.42 * grain + 0.38 * blades * detail;
            s.roughness = 0.88 + patch * 0.08;
            float2 grassBump = float2(
                field(pos * 17.0 + 1.3) - 0.5,
                field(pos * 17.0 + 6.9) - 0.5
            ) * (0.14 * detail);
            s.direction = normalize(normal + uAxis * grassBump.x + vAxis * grassBump.y);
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

    bool storefront = cell.y == 0u && world.y < 6.0;
    bool curtain = style >= 6u;
    bool brick = style <= 1u;
    bool limestone = style == 2u || style == 3u;
    bool granite = style == 4u || style == 5u;
    bool deco = surveyed && style == 3u;
    bool ribbon = surveyed && style == 7u;
    float2 opening = curtain ? float2(0.478, 0.436) :
                     (brick ? float2(0.258, 0.318) :
                     (limestone ? float2(0.315, 0.368) : float2(0.438, 0.295)));
    if (deco) opening = float2(0.307, 0.316);
    if (ribbon) opening = float2(0.485, 0.345);
    if (surveyed && style == 2u) opening = float2(0.275, 0.340);
    if (storefront) opening = float2(0.445, 0.43);

    float pane = band(d.x, opening.x, aa.x) * band(d.y, opening.y, aa.y);
    float frame = band(d.x, opening.x + 0.024, aa.x) * band(d.y, opening.y + 0.023, aa.y);
    float vMullion = band(d.x, 0.011, aa.x);
    float hTransom = band(abs(q.y - 0.16), 0.011, aa.y);
    if (surveyed && curtain && !storefront)
    {
        vMullion = 0.0;
        hTransom = 0.0;
    }
    float mullion = saturate(vMullion + hTransom);
    float glazing = saturate(pane - mullion);
    float trim = saturate(frame - glazing);

    // Wall tangent basis: T runs along +U horizontally, up is +Y.
    float3 up = float3(0.0, 1.0, 0.0);
    float3 tangent = normalize(cross(up, normal));

    // Architectural cladding base: brick, limestone ashlar, granite/concrete panels, or brushed metal curtain spandrels.
    float2 bVar = random_pair(stream, 7u, style);
    float3 masonry = tint * (brick ? 0.43 : 0.58);
    float2 masonrySlope = float2(0.0);
    float spandrelMetal = 0.0;
    float spandrelRough = 0.80;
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
        spandrelRough = 0.88;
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
        masonry *= 1.0 + (-joint * 0.18 + (noise(floor(ashlar)) - 0.5) * 0.10) * stoneVis;
        masonrySlope += float2(sign(seam.x) * smoothstep(0.45, 0.495, as.x),
                               sign(seam.y) * smoothstep(0.45, 0.495, as.y)) * (-0.20 * stoneVis);
        spandrelRough = 0.80;
        if (deco && !storefront)
        {
            // Recessed bronze spandrels between the continuous limestone piers.
            float recess = band(d.x, 0.34, aa.x);
            float bevel = band(abs(d.x - 0.36), 0.022, aa.x) * crisp;
            float flute = band(abs(d.x - 0.435), 0.015, aa.x) * crisp;
            masonry = lerp(masonry, float3(0.095, 0.078, 0.062), recess);
            masonry *= 1.0 - 0.26 * flute;
            masonrySlope.x -= sign(q.x) * (0.55 * bevel + 0.21 * flute);
            spandrelMetal = 0.78 * recess;
            spandrelRough = lerp(0.8, 0.37, recess);
        }
    }
    else if (granite)
    {
        // Mid-century granite / precast architectural concrete panels with subtle bevel joints & speckle.
        float2 panel = uv * float2(2.0, 2.0);
        float2 seam = frac(panel) - 0.5;
        float2 ap = abs(seam);
        float panelVis = 1.0 - smoothstep(0.04, 0.20, footprint.y);
        float joint = smoothstep(0.47, 0.496, max(ap.x, ap.y));
        float speckle = (field(uv * 38.0) - 0.5) * 0.12 * panelVis;
        masonry *= 1.0 + (-joint * 0.22 + (noise(floor(panel)) - 0.5) * 0.08 + speckle) * panelVis;
        masonrySlope += float2(sign(seam.x) * smoothstep(0.465, 0.496, ap.x),
                               sign(seam.y) * smoothstep(0.465, 0.496, ap.y)) * (-0.22 * panelVis);
        spandrelRough = (style == 4u) ? 0.56 : 0.76;
    }
    else
    {
        // Modern curtain-wall spandrel bands: brushed anodized aluminum, steel-blue, or bronze-anodized cladding.
        float brush = (field(float2(uv.x * 4.0, uv.y * 46.0)) - 0.5) * crisp;
        float3 coolAlloy = (style == 7u) ? float3(0.68, 0.73, 0.78) : float3(0.46, 0.56, 0.65);
        float3 warmAlloy = (style == 7u) ? float3(0.62, 0.60, 0.56) : float3(0.38, 0.35, 0.32);
        float3 alloy = lerp(coolAlloy, warmAlloy, bVar.x * 0.45) * (0.88 + 0.24 * tint);
        if (ribbon && !storefront)
        {
            // Dark continuous floor bands with a fine projecting metal lip.
            float lip = band(abs(q.y + 0.407), 0.014, aa.y) * crisp;
            alloy = lerp(float3(0.155, 0.174, 0.19), alloy, lip);
            masonrySlope.y += 0.38 * lip;
        }
        masonry = alloy * (0.94 + 0.08 * brush);
        masonrySlope += float2(0.0, brush * 0.05);
        spandrelMetal = 0.88;
        spandrelRough = (style == 7u) ? 0.24 : 0.28;
    }

    // Ground-floor dark polished granite lobby base & vertical canyon weathering streaks.
    if (storefront && !curtain)
    {
        masonry = lerp(masonry, masonry * 0.44 + float3(0.022, 0.023, 0.026), 0.72);
        spandrelRough = 0.36;
    }
    float canyonAO = 0.80 + 0.20 * smoothstep(0.0, 26.0, world.y);
    float streak = field(float2(dot(world.xz, tangent.xz) * 0.45, world.y * 0.045)) - 0.5;
    float ledge = storefront ? 0.0 : band(abs(q.y + opening.y + 0.034), 0.016, aa.y);
    if (!curtain)
    {
        masonry *= canyonAO * (0.93 + 0.14 * field(world.xz * 0.07 + world.y * 0.014) + 0.08 * streak + 0.22 * ledge);
    }
    else
    {
        masonry *= (0.92 + 0.08 * canyonAO);
    }

    // Physically calibrated linear metallic F0 for mullions and window frames (no more dark chalk plastic).
    float3 frameMetalColor = curtain
        ? ((style == 7u) ? float3(0.70, 0.74, 0.78) : float3(0.56, 0.62, 0.68))
        : (limestone ? float3(0.42, 0.31, 0.19) : float3(0.26, 0.28, 0.31));
    if (surveyed && storefront && limestone) frameMetalColor = float3(0.62, 0.42, 0.18);
    float frameMetalness = curtain ? 0.96 : (limestone ? 0.92 : 0.88);
    float frameRoughness = (curtain ? 0.21 : 0.28) + 0.07 * variation.x;
    float3 wall = lerp(masonry, frameMetalColor, trim);

    // Architectural bevel normals: recessed jambs, sunlit stone sills (upper floors only), shadowed lintels, mullions.
    float jambMask = band(abs(d.x - opening.x), 0.026, aa.x) * band(d.y, opening.y + 0.025, aa.y);
    float lintelMask = band(abs(q.y - opening.y), 0.024, aa.y) * band(d.x, opening.x + 0.025, aa.x);
    float sillMask = storefront ? 0.0 : (band(abs(q.y + opening.y + 0.020), 0.028, aa.y) * band(d.x, opening.x + 0.032, aa.x));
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

    // Per-tower NYC glass palette (emerald/teal Low-E, steel-sapphire, subtle bronze-tint, clear silver-blue)
    // with shaded interior rooms behind crisp sky/SSR glass reflections.
    float3 emeraldGlass = float3(0.010, 0.042, 0.044);
    float3 sapphireGlass = float3(0.012, 0.032, 0.068);
    float3 bronzeGlass = float3(0.034, 0.026, 0.018);
    float3 curtainTint = lerp(lerp(emeraldGlass, sapphireGlass, bVar.x), bronzeGlass, smoothstep(0.68, 0.96, bVar.y) * 0.65);
    float3 glassTint = curtain ? curtainTint : float3(0.014, 0.022, 0.030);
    float ndotv = saturate(dot(s.direction, view));
    float fresnel = pow(1.0 - ndotv, 4.0);
    float3 shadowedRoom = roomAlbedo * (storefront ? 0.36 : 0.26);
    float3 glass = lerp(shadowedRoom + glassTint * 0.45, glassTint, fresnel * 0.72);

    s.glow = roomGlow * glazing * near;
    float average = opening.x * opening.y * 3.8;
    float3 farTint = lerp(masonry, glassTint * 1.45, average);
    s.albedo = lerp(farTint, lerp(wall, glass, glazing), near);

    float glassWeight = lerp(average, glazing, near);
    float wallRough = lerp(spandrelRough, frameRoughness, trim * near);
    float glassRough = (curtain ? 0.06 : 0.095) + 0.055 * variation.x;
    s.roughness = lerp(wallRough, glassRough, glassWeight);

    float wallMetal = lerp(spandrelMetal, frameMetalness, trim * near);
    s.metal = wallMetal * (1.0 - glassWeight);
    // High dielectric reflectance on architectural coated glass drives crisp SSR & sky IBL.
    s.specular = lerp(0.42, sqrt(reflectance(curtain ? 1.82 : 1.56) / 0.16), glassWeight);
    return s;
}

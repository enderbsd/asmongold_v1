// From Hexsaga 4680e334, render/shaders/base/sampling.slang.
// Callers own the stream numbers and sample index.
public float2 random_pair(uint pixel, uint sample, uint stream)
{
    uint x = pixel * 747796405u + (stream + 1) * 2891336453u;
    uint a = ((x >> ((x >> 28) + 4)) ^ x) * 277803737u;
    uint b = ((a >> ((a >> 28) + 4)) ^ a) * 277803737u;
    return frac(float2(a >> 8, b >> 8) / 16777216.0 + float(sample % 65536) * float2(0.754877666,0.569840296));
}

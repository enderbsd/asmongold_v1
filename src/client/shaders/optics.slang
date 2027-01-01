// From Hexsaga 4680e334, render/shaders/media/optics.slang.
public float reflectance(float ior)
{
    float r = (ior - 1.0) / (ior + 1.0);
    return r * r;
}

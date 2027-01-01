#version 440

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    vec2 itemSize;
    vec2 cardSize;
    float radius;
    float expand;
    float ring;
    float time;
    float coverAspect;
    float bannerAspect;
    float artless;
    float scrim;
    float brightness;
    float viewTop;
    float viewBottom;
    float fadeTop;
    float fadeBottom;
    float contour;
    vec4 surface;
} ubuf;

layout(binding = 1) uniform sampler2D cover;
layout(binding = 2) uniform sampler2D banner;

const float RING_OFFSET = 4.5;
const float RING_HALF_WIDTH = 1.25;
const float RING_BASE = 0.65;
const float RING_SWING = 0.3;
const float SHADOW = 0.5;
const float SHADOW_REACH = 9.0;
const float GLINT_SLANT = 0.55;
const float GLINT_FALLOFF = 260.0;
const float GLINT_DELAY = 0.5;
const float GLINT_SPAN = 1.6;
const float GLINT_CYCLE = 9.0;
const float SCRIM_START = 0.4;
const float SCRIM_DEPTH = 0.85;
const float TAU = 6.2831853;
const int RING_TAPS = 32;
const int SHADOW_TAPS = 12;
const int SHADOW_RINGS = 5;
const float SHADOW_STEP = 4.0;

float roundedBox(vec2 point, vec2 extent, float rounding) {
    rounding = min(rounding, min(extent.x, extent.y));
    vec2 corner = abs(point) - extent + rounding;
    return length(max(corner, 0.0)) + min(max(corner.x, corner.y), 0.0) - rounding;
}

float coverage(float distance) {
    return clamp(0.5 - distance / max(fwidth(distance), 1e-4), 0.0, 1.0);
}

vec2 coverUv(vec2 local, vec2 halfBox, float artAspect) {
    float boxAspect = halfBox.x / halfBox.y;
    vec2 uv = local / (2.0 * halfBox);
    if (boxAspect > artAspect) uv.y *= artAspect / boxAspect;
    else uv.x *= boxAspect / artAspect;
    return uv + 0.5;
}

float ringOpacity(vec2 local) {
    float angle = atan(local.y, local.x);
    float waves = 0.5 * sin(angle * 2.0 - ubuf.time * 0.9)
        + 0.3 * sin(angle * 3.0 + ubuf.time * 0.6 + 1.7)
        + 0.2 * sin(angle * 5.0 - ubuf.time * 1.3 + 4.1);
    return RING_BASE + RING_SWING * waves;
}

float glintAt(vec2 point, vec2 size) {
    float progress = smoothstep(0.0, 1.0, clamp(mod(ubuf.time - GLINT_DELAY, GLINT_CYCLE) / GLINT_SPAN, 0.0, 1.0));
    float reach = size.x + size.y * GLINT_SLANT;
    float offset = point.x + point.y * GLINT_SLANT - mix(-GLINT_FALLOFF, reach + GLINT_FALLOFF, progress);
    return exp(-offset * offset / 450.0) * 0.5 + exp(-offset * offset / 14000.0) * 0.16;
}

float silhouette(vec2 local, vec2 halfSize, float pixel) {
    float inside = clamp(0.5 - roundedBox(local, halfSize, ubuf.radius) / pixel, 0.0, 1.0);
    return inside * texture(cover, coverUv(local, halfSize, ubuf.coverAspect)).a;
}

vec2 direction(int tap, int taps, float twist) {
    float angle = (float(tap) + twist) * TAU / float(taps);
    return vec2(cos(angle), sin(angle));
}

float grown(vec2 local, vec2 halfSize, float pixel, float reach) {
    float widest = silhouette(local, halfSize, pixel);
    for (int tap = 0; tap < RING_TAPS; tap++) {
        widest = max(widest, silhouette(local + direction(tap, RING_TAPS, 0.0) * reach, halfSize, pixel));
    }
    return widest;
}

float contourRing(vec2 local, vec2 halfSize, float pixel) {
    return grown(local, halfSize, pixel, RING_OFFSET + RING_HALF_WIDTH)
        - grown(local, halfSize, pixel, RING_OFFSET - RING_HALF_WIDTH);
}

float contourShade(vec2 local, vec2 halfSize, float pixel) {
    float shade = 0.0;
    float total = 0.0;
    for (int ring = 1; ring <= SHADOW_RINGS; ring++) {
        float reach = float(ring) * SHADOW_STEP;
        float weight = exp(-reach / SHADOW_REACH);
        for (int tap = 0; tap < SHADOW_TAPS; tap++) {
            shade += weight * silhouette(local + direction(tap, SHADOW_TAPS, 0.5 * float(ring)) * reach, halfSize, pixel);
            total += weight;
        }
    }
    return min(2.0 * shade / total, 1.0);
}

void main() {
    vec2 halfSize = ubuf.cardSize * 0.5;
    vec2 local = (qt_TexCoord0 - 0.5) * ubuf.itemSize;
    float edge = roundedBox(local, halfSize, ubuf.radius);
    float fill = coverage(edge);

    vec4 image = ubuf.artless > 0.5 ? vec4(0.0) : mix(
        texture(cover, coverUv(local, halfSize, ubuf.coverAspect)),
        texture(banner, coverUv(local, halfSize, ubuf.bannerAspect)),
        smoothstep(0.1, 0.9, ubuf.expand)
    );
    bool contoured = ubuf.contour > 0.5 && ubuf.artless < 0.5;
    float body = contoured ? image.a : 1.0;
    vec3 art = image.rgb + ubuf.surface.rgb * (body - image.a);
    float depth = (local.y + halfSize.y) / ubuf.cardSize.y;
    art *= ubuf.brightness * (1.0 - ubuf.scrim * SCRIM_DEPTH * smoothstep(SCRIM_START, 1.0, depth));

    float glint = ubuf.ring * glintAt(local + halfSize, ubuf.cardSize);
    art += glint * body;

    float ringShape = coverage(abs(edge - RING_OFFSET) - RING_HALF_WIDTH);
    float shade = exp(-max(edge, 0.0) / SHADOW_REACH);
    if (contoured) {
        float pixel = max(fwidth(local.x), 1e-4);
        bool open = fill * body < 1.0;
        ringShape = open && ubuf.ring > 0.0 ? contourRing(local, halfSize, pixel) : 0.0;
        shade = open ? contourShade(local, halfSize, pixel) : 0.0;
    }
    float ringAlpha = ubuf.ring * ringShape * min(ringOpacity(local) + glint, 1.0);
    shade *= SHADOW;

    vec3 color = art * fill * (1.0 - ringAlpha) + ringAlpha;
    float alpha = fill * body * (1.0 - ringAlpha) + ringAlpha;
    float y = local.y + halfSize.y;
    float edges = smoothstep(ubuf.viewTop, ubuf.viewTop + max(ubuf.fadeTop, 0.001), y)
        * (1.0 - smoothstep(ubuf.viewBottom - max(ubuf.fadeBottom, 0.001), ubuf.viewBottom, y));
    fragColor = vec4(color, alpha + shade * (1.0 - alpha)) * ubuf.qt_Opacity * edges;
}

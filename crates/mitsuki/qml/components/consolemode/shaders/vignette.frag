#version 440

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
} ubuf;

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

void main() {
    vec2 screen = qt_TexCoord0;

    float bottomMask = smoothstep(0.45, 1.0, screen.y) * 0.8;

    float fromCenter = abs(screen.x - 0.5) * 2.0;
    float sideMask = smoothstep(0.55, 1.0, fromCenter) * smoothstep(0.0, 0.8, screen.y) * 0.4;

    float darken = pow(max(bottomMask, sideMask), 1.2);

    fragColor = vec4(0.0, 0.0, 0.0, darken) * ubuf.qt_Opacity;
}

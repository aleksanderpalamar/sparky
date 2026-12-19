#version 100

//_DEFINES_

precision highp float;

varying vec2 v_coords;

uniform sampler2D tex;
uniform float alpha;
uniform vec2 size;
uniform vec4 window;
uniform vec3 mouth;
uniform float form;
uniform float slide;
#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

const float PI = 3.14159265;

void main() {
    vec2 point = v_coords * size;
    float neck = mouth.z;
    float travel = max(neck - window.y, 1.0);
    float along = clamp((point.y - window.y) / travel, 0.0, 1.0);
    float bend = (1.0 - cos(PI * along)) * 0.5 * form;
    float left = mix(window.x, mouth.x, bend);
    float right = mix(window.z, mouth.y, bend);
    float u = (point.x - left) / max(right - left, 1.0);
    float v = (point.y - window.y - slide * travel) / max(window.w - window.y, 1.0);
    if (point.y >= neck || u < 0.0 || u >= 1.0 || v < 0.0 || v >= 1.0) {
        discard;
    }
    gl_FragColor = texture2D(tex, vec2(u, v)) * alpha;
}

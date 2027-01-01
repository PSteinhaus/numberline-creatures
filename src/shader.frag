#version 300 es
precision highp float;
precision highp int;
uniform vec2 u_res;
uniform float u_time, u_ext;
uniform int u_mode, u_n;
uniform vec4 u_seg[64], u_rad[64], u_col[64];
in vec2 v_p;
out vec4 color;

float hash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5); }

void wasser() {
  vec2 p = (gl_FragCoord.xy - u_res * 0.5) / min(u_res.x, u_res.y);
  vec3 c = mix(vec3(0.02, 0.15, 0.38), vec3(0.008, 0.055, 0.17), smoothstep(0.0, 0.8, length(p - vec2(0.35, 0.05))));
  c = mix(c, vec3(0.005, 0.025, 0.09), smoothstep(0.5, 1.3, length(p + vec2(0.2, 0.15))));
  for (int i = 1; i <= 4; i++) { // 1-3: scharfe Körnchen, 4: unscharfes Bokeh
    float f = float(i);
    float dichte = i == 4 ? 4.0 : 7.0 * f;
    vec2 q = p * dichte + vec2(u_time * 0.02 * f, u_time * 0.035) + f * 13.0;
    vec2 id = floor(q);
    if (hash(id + 5.0) > (i == 4 ? 0.25 : 0.4)) continue;
    float l = length(fract(q) - (vec2(hash(id), hash(id + 7.0)) * 0.6 + 0.2));
    float a = i == 4 ? smoothstep(0.2, 0.0, l) * 0.16 : smoothstep(0.035, 0.005, l) * 0.6 / f;
    c += vec3(0.6, 0.8, 1.0) * a;
  }
  color = vec4(c, 1);
}

void main() {
  if (u_mode == 0) { wasser(); return; }
  float px = fwidth(v_p.x);
  vec3 c = vec3(0);
  float a = 0.0, schein = 0.0;
  vec3 hof = vec3(0);
  for (int i = 0; i < u_n; i++) {
    vec2 pa = v_p - u_seg[i].xy, ba = u_seg[i].zw - u_seg[i].xy;
    float d;
    if (u_rad[i].z > 0.5) {
      d = abs(length(pa) - u_rad[i].x) - u_rad[i].y;
    } else {
      float h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0);
      d = length(pa - ba * h) - mix(u_rad[i].x, u_rad[i].y, h);
    }
    float deck = smoothstep(px, -px, d) * u_col[i].a;
    c = c * (1.0 - deck) + u_col[i].rgb * deck;
    a = a * (1.0 - deck) + deck;
    float g = exp(-max(d, 0.0) * 7.0) * u_col[i].a;
    if (g > schein) { schein = g; hof = u_col[i].rgb; }
  }
  float rand = smoothstep(u_ext, u_ext - 0.5, length(v_p));
  color = vec4(c + hof * schein * 0.3 * rand, a); // vormultipliziert, Schein additiv
}

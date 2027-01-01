#version 300 es
uniform vec2 u_res, u_center;
uniform float u_half, u_ext;
uniform int u_mode;
out vec2 v_p;
void main() {
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
  v_p = c * u_ext;
  vec2 px = u_center + c * u_half;
  vec2 ndc = (px / u_res * 2.0 - 1.0) * vec2(1, -1);
  gl_Position = vec4(u_mode == 0 ? c : ndc, 0, 1);
}

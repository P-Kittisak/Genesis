//! โค้ดของการ์ดจอทั้งหมด

/// ส่วนที่ทุกโปรแกรมใช้ร่วมกัน
pub const COMMON: &str = r#"
layout(std140) uniform Frame {
  mat4 u_view;
  mat4 u_shade[2];
  vec4 u_eye;      // ตากล้อง, ระยะถึงจุดที่มอง
  vec4 u_aim;      // จุดที่มอง, 1/(2 รัศมีดาว)
  vec4 u_sun;      // ทิศดวงอาทิตย์, ความมืดของสุริยุปราคา
  vec4 u_day;      // สีแดด, เวลา
  vec4 u_high;     // สีฟ้าด้านบน, ควันอุตสาหกรรม
  vec4 u_low;      // สีขอบฟ้า, แสงวาบ
  vec4 u_season;   // หิมะ, ดอกไม้, โลกร้อน, ดาว (0 เขียว 1 น้ำแข็ง 2 ลาวา 3 สมุทร)
  vec4 u_screen;   // กว้าง สูง, ช่องต่อพิกเซล CSS ตรงจุดที่มอง, ระยะที่เงาเริ่มจาง
  vec4 u_fine;     // ความละเอียดของผิวและแสง (0 เบา 1 เต็ม 2 สูงสุด)
};
uniform highp sampler2D u_height;
uniform sampler2D u_noise;
const float FINE = 2.0;
const ivec2 GRID = ivec2(641, 401);
const vec2 SIZE = vec2(320.0, 200.0);

vec3 bend(vec3 p) {
  vec2 d = p.xz - u_aim.xz;
  p.y -= dot(d, d) * u_aim.w;
  return p;
}
float depthAt(vec2 p) {
  vec2 out_of = max(max(-p, p - SIZE), 0.0);
  vec2 g = clamp(p * FINE, vec2(0.0), vec2(GRID) - 1.001);
  ivec2 i = ivec2(g);
  vec2 f = g - vec2(i);
  float a = texelFetch(u_height, i, 0).r, b = texelFetch(u_height, i + ivec2(1, 0), 0).r;
  float c = texelFetch(u_height, i + ivec2(0, 1), 0).r, d = texelFetch(u_height, i + ivec2(1, 1), 0).r;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y) - (out_of.x + out_of.y) * 0.4;
}
float groundAt(vec2 p) { return max(depthAt(p), 0.0); }
vec4 grit(vec2 p) { return texture(u_noise, p); }
float hash1(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
"#;

/// แสงและหมอก ใช้ในส่วนระบายสี
pub const LIGHT: &str = r#"
uniform highp sampler2DShadow u_shadow;
float sunlight(vec3 p, float slope) {
  float far = length(p.xz - u_aim.xz);
  float fade = 1.0 - smoothstep(u_screen.w * 0.72, u_screen.w, far);
  if (fade <= 0.0) return 1.0;
  float sum = 0.0;
  for (int k = 0; k < 2; k++) {
    vec4 q = u_shade[k] * vec4(p, 1.0);
    vec3 s = q.xyz * 0.5 + 0.5;
    if (any(lessThan(s.xy, vec2(0.01))) || any(greaterThan(s.xy, vec2(0.99))) || s.z > 1.0) continue;
    s.z -= (0.0007 + 0.0012 * (1.0 - slope)) * (k == 0 ? 1.0 : 1.6);
    s.x = (s.x + float(k)) * 0.5;
    vec2 px = vec2(0.5, 1.0) / float(textureSize(u_shadow, 0).y);
    float turn = hash1(gl_FragCoord.xy) * 6.283;
    if (u_fine.x > 0.5) {
      // จุดสุ่มแบบเกลียว เงาจึงนุ่มและไม่เห็นขั้น
      int taps = u_fine.x > 1.5 ? 16 : 9;
      for (int j = 0; j < taps; j++) {
        float f = (float(j) + 0.5) / float(taps), w = turn + float(j) * 2.39996;
        sum += texture(u_shadow, vec3(s.xy + vec2(cos(w), sin(w)) * sqrt(f) * (u_fine.x > 1.5 ? 2.9 : 1.9) * px, s.z));
      }
      return mix(1.0, sum / float(taps), fade);
    }
    vec2 r = vec2(cos(turn), sin(turn)) * 1.35;
    sum = texture(u_shadow, s) * 0.2
      + texture(u_shadow, vec3(s.xy + r * px, s.z)) * 0.2 + texture(u_shadow, vec3(s.xy - r * px, s.z)) * 0.2
      + texture(u_shadow, vec3(s.xy + vec2(-r.y, r.x) * px, s.z)) * 0.2 + texture(u_shadow, vec3(s.xy + vec2(r.y, -r.x) * px, s.z)) * 0.2;
    return mix(1.0, sum, fade);
  }
  return 1.0;
}
float cloudShade(vec2 p) {
  float t = u_day.w;
  float c = grit(p * 0.0052 + vec2(t * 0.0011, t * 0.0005)).r * 0.65 + grit(p * 0.017 + vec2(t * 0.0021, 0.0)).g * 0.35;
  return 1.0 - 0.34 * smoothstep(0.53, 0.68, c);
}
vec3 skyward(vec3 n) { return mix(u_low.rgb * 0.55, u_high.rgb, clamp(n.y * 0.5 + 0.5, 0.0, 1.0)); }
/// แสงรวม: แดด ฟ้า และแสงสะท้อนจากพื้น
vec3 glow_from(vec3 n, vec3 p, float ao, float wrap) {
  float face = dot(n, u_sun.xyz);
  float d = clamp((face + wrap) / (1.0 + wrap), 0.0, 1.0);
  float lit = d > 0.0 ? sunlight(p + n * 0.012, clamp(face, 0.0, 1.0)) : 0.0;
  vec3 bounce = vec3(0.20, 0.23, 0.12) * clamp(0.6 - n.y * 0.6, 0.0, 1.0);
  vec3 ambient = (skyward(n) * 0.62 + bounce) * mix(0.34, 1.0, ao) * ao;
  return ambient + u_day.rgb * d * lit * cloudShade(p.xz) * mix(0.72, 1.0, ao);
}
vec3 tone(vec3 c) {
  c *= 1.0 - u_sun.w * 0.86;
  c = c * (2.35 * c + 0.05) / (c * (2.2 * c + 0.62) + 0.13);
  float g = dot(c, vec3(0.30, 0.59, 0.11));
  c = max(mix(vec3(g), c, 1.07), 0.0);
  return pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
}
vec3 air(vec3 c, vec3 p) {
  float d = length(p - u_eye.xyz) / u_eye.w;
  float haze = 1.0 - exp(-pow(max(d - 0.9, 0.0) * 0.30, 1.6));
  vec3 far = mix(u_low.rgb, vec3(0.62, 0.50, 0.34), u_high.w * 0.6);
  return mix(c, far, haze * 0.82);
}
/// ฟ้าที่ผิวมันสะท้อน มีเมฆเมื่อใช้ความละเอียดเต็ม
vec3 mirror(vec3 r) {
  vec3 c = mix(u_low.rgb, u_high.rgb, clamp(r.y * 1.25, 0.0, 1.0));
  if (u_fine.x < 0.5) return c;
  vec2 w = r.xz / (abs(r.y) + 0.28);
  float puff = grit(w * 0.055 + vec2(u_day.w * 0.0008, 0.0)).r * 0.6 + grit(w * 0.17 + 0.3).g * 0.4;
  return mix(c, vec3(0.92, 0.95, 1.0) * (0.5 + 0.3 * u_day.r), smoothstep(0.52, 0.68, puff) * smoothstep(0.0, 0.25, r.y) * 0.7);
}
/// ผิวนูนตามความสูง `high` หน่วยโลก
vec3 emboss(vec3 n, vec3 p, float high) {
  vec3 a = dFdx(p), b = dFdy(p), r1 = cross(b, n), r2 = cross(n, a);
  float det = dot(a, r1);
  // ขอบที่ความสูงขาดเป็นขั้นจะชันเกินจริง จำกัดไว้ไม่ให้เกิดจุดดำ
  vec2 rise = vec2(dFdx(high) / max(length(a), 1e-7), dFdy(high) / max(length(b), 1e-7));
  rise = clamp(rise, -0.55, 0.55) * vec2(length(a), length(b));
  vec3 m = abs(det) * n - sign(det) * (rise.x * r1 + rise.y * r2);
  return dot(m, m) > 0.0 ? normalize(m) : n;
}
vec3 linear(vec3 c) { return c * c * (c * 0.305306 + 0.694694); }
"#;

pub const MODEL_VERTEX: &str = r#"
layout(location=0) in vec3 a_pos;
layout(location=1) in vec4 a_normal;
layout(location=2) in vec4 a_color;
layout(location=3) in vec4 a_misc;
#ifndef GRASS
layout(location=4) in vec4 i_place;  // ตำแหน่ง, ขนาด
layout(location=5) in vec2 i_turn;   // มุมหมุน, ท่าทาง.จังหวะ
layout(location=6) in vec4 i_tint;   // สีอาณาจักร, ไหม้
layout(location=7) in vec4 i_extra;  // สีผิว, สีผม, สว่าง, หิมะ
#else
uniform vec4 u_field;                // มุมแปลง x y, ระยะห่างกอ, จำนวนต่อแถว
uniform highp usampler2D u_land;
#endif
uniform int u_rig;
uniform vec3 u_pivot[8];
#ifdef SHADOW
uniform mat4 u_light;
#endif
out vec3 v_obj;
out vec3 v_on;
out vec3 v_pos;
out vec3 v_n;
out vec2 v_uv;
out vec3 v_color;
out float v_ao;
flat out vec4 v_tint;
flat out vec4 v_extra;
flat out ivec2 v_kind; // วัสดุ, รหัสช่องสี

vec3 spin(vec3 p, int axis, float a) {
  float c = cos(a), s = sin(a);
  if (axis == 0) return vec3(p.x, p.y * c - p.z * s, p.y * s + p.z * c);
  if (axis == 1) return vec3(p.x * c + p.z * s, p.y, p.z * c - p.x * s);
  return vec3(p.x * c - p.y * s, p.x * s + p.y * c, p.z);
}
void swing(inout vec3 p, inout vec3 n, vec3 pivot, int axis, float a) {
  p = spin(p - pivot, axis, a) + pivot;
  n = spin(n, axis, a);
}
void main() {
  vec3 p = a_pos, n = a_normal.xyz / 127.0;
  int bone = int(a_normal.w);
  float time = u_day.w;
#ifdef GRASS
  float id = float(gl_InstanceID);
  vec2 cell = vec2(mod(id, u_field.w), floor(id / u_field.w));
  vec2 slot = floor(u_field.xy / u_field.z) + cell;
  vec2 luck = vec2(hash1(slot), hash1(slot + 17.3));
  vec2 at = (slot + luck) * u_field.z;
  float high = depthAt(at);
  uvec4 land = texelFetch(u_land, clamp(ivec2(at), ivec2(0), ivec2(SIZE) - 1), 0);
  uint biome = land.r & 15u;
  bool green = biome == 2u || biome == 3u || biome == 5u || biome == 6u || biome == 10u || biome == 7u;
  float far = length(at - u_aim.xz) / (u_field.z * u_field.w * 0.5);
  float size = 0.15 * (0.55 + 0.75 * luck.x) * (1.0 - smoothstep(0.35, 1.0, far)) * clamp(u_field.z / 0.055, 0.9, 1.9);
  float patchy = grit(at * 0.21).r + grit(at * 0.047).g * 0.6;
  if (!green || (land.r >> 4) % 8u != 0u || high < 0.09 || patchy < 0.74 || (u_season.w > 1.5 && u_season.w < 2.5) || (u_season.w > 0.5 && u_season.w < 1.5 && biome > 3u) || u_season.x > 0.75) size = 0.0;
  vec4 place = vec4(at.x, high, at.y, size);
  vec2 turn = vec2(luck.y * 6.283, 0.0);
  vec4 tint = vec4(1.0, 1.0, 1.0, 0.0), extra = vec4(0.0);
  vec3 dry = mix(vec3(0.46, 0.68, 0.20), vec3(0.66, 0.76, 0.26), luck.y * 0.6 + 0.4 * smoothstep(0.7, 1.1, patchy));
  if (biome == 3u) dry = vec3(0.86, 0.76, 0.40);
  if (biome == 5u || biome == 6u || biome == 7u) dry *= vec3(0.74, 0.86, 0.9);
#else
  vec4 place = i_place, tint = i_tint, extra = i_extra;
  vec2 turn = i_turn;
#endif
  float pose = floor(turn.y), beat = fract(turn.y) * 6.28318;
  if (u_rig == 2) {
    if (pose > 0.5 && pose < 1.5) {
      float s = sin(beat);
      if (bone == 4) swing(p, n, u_pivot[4], 0, s * 0.75);
      if (bone == 5) swing(p, n, u_pivot[5], 0, -s * 0.75);
      if (bone == 2) swing(p, n, u_pivot[2], 0, -s * 0.6);
      if (bone == 3) swing(p, n, u_pivot[3], 0, s * 0.6);
      p.y += abs(cos(beat)) * 0.035;
    } else if (pose > 1.5 && pose < 2.5) {
      float s = sin(beat);
      if (bone == 2 || bone == 3) swing(p, n, u_pivot[bone], 0, -1.5 + s * 0.7);
      if (bone < 4) swing(p, n, vec3(0.0, 0.36, 0.0), 0, 0.18 + s * 0.12);
    } else if (pose > 2.5 && pose < 3.5) {
      float s = sin(beat * 2.0);
      if (bone == 2) swing(p, n, u_pivot[2], 2, 2.3 + s * 0.4);
      if (bone == 3) swing(p, n, u_pivot[3], 2, -2.3 + s * 0.4);
      if (bone == 4) swing(p, n, u_pivot[4], 0, s * 0.9);
      if (bone == 5) swing(p, n, u_pivot[5], 0, -s * 0.9);
    } else if (pose > 3.5) {
      float s = sin(beat);
      if (bone == 2) swing(p, n, u_pivot[2], 2, 2.5 + s * 0.3);
      if (bone == 3) swing(p, n, u_pivot[3], 2, -2.5 - s * 0.3);
      p.y += abs(s) * 0.12;
    } else {
      float s = sin(beat);
      if (bone == 1) swing(p, n, u_pivot[1], 1, s * 0.4);
      if (bone == 2) swing(p, n, u_pivot[2], 2, 0.05 + s * 0.03);
      if (bone == 3) swing(p, n, u_pivot[3], 2, -0.05 - s * 0.03);
    }
  } else if (u_rig == 3) {
    float s = sin(beat) * (pose > 0.5 ? 0.7 : 0.0);
    if (bone == 2 || bone == 5) swing(p, n, u_pivot[bone], 0, s);
    if (bone == 3 || bone == 4) swing(p, n, u_pivot[bone], 0, -s);
    if (bone == 1) swing(p, n, u_pivot[1], 0, pose > 0.5 ? sin(beat * 2.0) * 0.08 : 0.55 + sin(beat) * 0.2);
    if (pose > 0.5) p.y += abs(cos(beat)) * 0.05;
  } else if (u_rig == 4) {
    if (bone == 1) swing(p, n, u_pivot[1], 2, time * 0.9 + turn.y * 6.0);
  } else if (u_rig == 5) {
    float s = sin(beat);
    if (bone == 1) swing(p, n, u_pivot[1], 2, s * 0.55 + 0.12);
    if (bone == 2) swing(p, n, u_pivot[2], 2, -s * 0.55 - 0.12);
    p.y -= s * 0.06;
  } else if (u_rig == 6) {
    if (bone == 1) {
      float u = a_misc.z / 255.0;
      float w = time * 5.0 + beat - u * 5.5;
      p.z += sin(w) * 0.22 * u;
      p.y += cos(w * 0.8) * 0.06 * u - u * u * 0.12;
      n = normalize(n + vec3(-cos(w) * 0.8 * u, 0.0, 0.0));
    }
  } else if (u_rig == 7) {
    float h = clamp(a_pos.y / 6.4, 0.0, 1.0);
    float a = sin(time * 1.3 + beat - h * 2.6) * 0.62 * h;
    vec3 pivot = vec3(0.0, 0.6, 0.0);
    swing(p, n, pivot, 2, a);
    swing(p, n, pivot, 0, sin(time * 0.9 + beat * 1.7 - h * 2.0) * 0.5 * h);
  }
  v_obj = p;
  v_on = n;
  float c = cos(turn.x), s = sin(turn.x);
  vec3 q = vec3(p.x * c + p.z * s, p.y, p.z * c - p.x * s);
  n = vec3(n.x * c + n.z * s, n.y, n.z * c - n.x * s);
  vec3 w = place.xyz + q * place.w;
  if (u_rig == 1) {
    // ลมพัดเป็นระลอกไปทั่วป่า
    float gust = sin(time * 1.3 + place.x * 0.55 + place.z * 0.35) + 0.5 * sin(time * 2.9 + place.x * 1.7 + a_pos.y);
    float lean = max(a_pos.y, 0.0) * place.w * 0.028;
    w.xz += vec2(gust, gust * 0.4) * lean * (a_pos.y < 0.6 ? 2.0 : 1.0);
    float m = a_misc.x;
    if (m == 14.0) w += n * sin(time * 3.1 + dot(a_pos, vec3(7.0, 5.0, 9.0))) * 0.03 * place.w;
  }
  if (u_rig == 8) w.y += sin(time * 1.4 + beat) * 0.09 * place.w;
  v_pos = w;
  v_n = n;
  v_uv = a_misc.zw / 255.0;
  v_ao = a_misc.y / 255.0;
  v_color = a_color.rgb / 255.0;
#ifdef GRASS
  v_color = dry * (0.80 + clamp(a_pos.y, 0.0, 0.4) * 0.75);
  v_ao = 0.82 + clamp(a_pos.y * 0.6, 0.0, 0.18);
  if (u_fine.x > 0.5) {
    // โคนกอมืดเฉพาะตอนมองใกล้ จากไกลทุ่งต้องสดเท่าเดิม
    v_ao = mix(v_ao, 0.58 + clamp(a_pos.y * 1.3, 0.0, 0.42), 1.0 - smoothstep(0.028, 0.060, u_field.z));
    // ดอกไม้เล็กๆ แทรกในทุ่ง
    if (luck.y > 0.93 && u_season.x < 0.3 && biome != 3u) {
      vec3 petal = luck.x < 0.34 ? vec3(1.0, 0.95, 0.86) : luck.x < 0.67 ? vec3(1.0, 0.80, 0.22) : vec3(0.86, 0.46, 0.78);
      v_color = mix(v_color, petal, smoothstep(0.20, 0.27, a_pos.y));
    }
  }
  v_n = normalize(vec3(n.x * 0.3, 1.0, n.z * 0.3));
#endif
  v_tint = tint;
  v_extra = extra;
  v_kind = ivec2(int(a_misc.x), int(a_color.w));
#ifdef SHADOW
  gl_Position = u_light * vec4(w, 1.0);
#else
  gl_Position = u_view * vec4(bend(w), 1.0);
#endif
}"#;

pub const SHADOW_FRAGMENT: &str = r#"
in vec2 v_uv;
flat in ivec2 v_kind;
void main() {
  if (v_kind.x == 14) {
    vec2 q = v_uv - 0.5;
    if (abs(q.x) * 2.2 + q.y * q.y * 3.6 > 0.9) discard;
  }
}"#;

pub const MODEL_FRAGMENT: &str = r#"
in vec3 v_obj;
in vec3 v_on;
in vec3 v_pos;
in vec3 v_n;
in vec2 v_uv;
in vec3 v_color;
in float v_ao;
flat in vec4 v_tint;
flat in vec4 v_extra;
flat in ivec2 v_kind;
out vec4 color;

vec3 skin(float k) {
  vec3 a = vec3(0.98, 0.80, 0.66), b = vec3(0.86, 0.62, 0.44), c = vec3(0.62, 0.40, 0.27), d = vec3(0.40, 0.25, 0.18);
  return k < 0.33 ? mix(a, b, k * 3.0) : k < 0.66 ? mix(b, c, k * 3.0 - 1.0) : mix(c, d, k * 3.0 - 2.0);
}
vec3 hair(float k) {
  if (k < 0.24) return vec3(0.13, 0.10, 0.12);
  if (k < 0.42) return vec3(0.36, 0.21, 0.13);
  if (k < 0.55) return vec3(0.93, 0.72, 0.32);
  if (k < 0.68) return vec3(0.90, 0.36, 0.14);
  if (k < 0.78) return vec3(0.86, 0.86, 0.88);
  if (k < 0.86) return vec3(0.28, 0.72, 0.76);
  if (k < 0.93) return vec3(0.92, 0.36, 0.60);
  return vec3(0.50, 0.72, 0.28);
}
void main() {
  int mat = v_kind.x;
  vec3 n = normalize(v_n);
  vec3 on = normalize(v_on);
  vec3 base = v_color;
  if (v_kind.y == 255) base *= v_tint.rgb;
  else if (v_kind.y == 200) base *= skin(v_extra.r);
  else if (v_kind.y == 150) base *= hair(v_extra.g);
  else if (v_kind.y == 100) base *= mix(vec3(0.30, 0.32, 0.44), v_tint.brg * 0.6, 0.35);
  base = linear(base);
  vec3 o = v_obj;
  vec3 an = abs(on);
  vec2 uv = an.y > 0.72 ? o.xz : an.x > an.z ? o.zy : o.xy;
  float foot = length(fwidth(o)) + 1e-5;
  float near = 1.0 - smoothstep(0.03, 0.16, foot);
  vec4 g = grit(uv * 0.23), h = grit(uv * 0.9 + 0.37);
  float rough = 0.9, shine = 0.0, wrap = 0.0, glow = 0.0, high = 0.0;

  if (mat == 14) {
    vec2 q = v_uv - 0.5;
    float edge = 0.9 - abs(q.x) * 2.2 - q.y * q.y * 3.6;
    if (edge < 0.0) discard;
    base *= 0.84 + 0.36 * v_uv.y;
    base *= 1.0 - 0.18 * near * (1.0 - smoothstep(0.0, 0.05, abs(q.x)));
    wrap = 0.45;
  } else if (mat == 1) {
#ifndef GRASS
    base *= 0.80 + 0.42 * h.r;
#endif
    wrap = 0.35;
  } else if (mat == 2) {
    float row = uv.y * 5.5;
    float gap = smoothstep(0.0, 0.09, abs(fract(row) - 0.5) * -1.0 + 0.5);
    float grain = grit(vec2(uv.x * 0.35, uv.y * 3.1)).g;
    base *= mix(1.0, (0.70 + 0.52 * grain) * (0.52 + 0.48 * gap) * (0.92 + 0.16 * hash1(vec2(floor(row), 3.0))), near);
    high = gap * 0.016 + grain * 0.018;
  } else if (mat == 3 || mat == 4) {
    vec2 s = mat == 4 ? vec2(0.30, 0.13) : vec2(0.62, 0.34);
    vec2 b = uv / s;
    b.x += 0.5 * mod(floor(b.y), 2.0);
    vec2 f = fract(b), id = floor(b);
    vec2 edge = min(f, 1.0 - f) * s;
    float joint = 1.0 - smoothstep(0.008, mat == 4 ? 0.022 : 0.034, min(edge.x, edge.y));
    float vary = 0.80 + 0.36 * hash1(id + 3.1);
    vec3 mortar = mat == 4 ? base * 0.5 + 0.20 : base * 0.50;
    base = mix(base * (0.9 + 0.2 * g.r), mix(base * vary * (0.84 + 0.32 * h.r), mortar, joint * 0.8), near);
    high = (1.0 - joint) * (mat == 4 ? 0.016 : 0.026) + h.r * 0.014 + hash1(id) * 0.008;
  } else if (mat == 5) {
    float slope = max(length(vec2(on.x, on.z)), 0.25);
    float along = an.x > an.z ? o.z : o.x;
    float row = o.y / slope * 4.6;
    float col = along * 4.6 + 0.5 * mod(floor(row), 2.0);
    vec2 f = vec2(fract(col), fract(row));
    float scale = f.y - 0.36 * pow(abs(f.x * 2.0 - 1.0), 2.0);
    float shadow = smoothstep(-0.12, 0.42, scale);
    base *= mix(1.0, (0.56 + 0.56 * shadow) * (0.86 + 0.28 * hash1(floor(vec2(col, row)))), near);
    high = shadow * 0.030 + (1.0 - pow(abs(f.x * 2.0 - 1.0), 2.0)) * 0.018;
    rough = 0.6;
    shine = u_fine.x > 0.5 ? 0.22 : 0.10;
  } else if (mat == 6) {
    float along = an.x > an.z ? o.z : o.x;
    float straw = grit(vec2(along * 1.9, o.y * 0.17)).r;
    float layer = fract(o.y * 2.3 + straw * 0.3);
    base *= mix(1.0, (0.62 + 0.72 * straw) * (0.74 + 0.30 * layer), near) * (0.9 + 0.2 * g.g);
    high = straw * 0.05 + layer * 0.03;
  } else if (mat == 7) {
    rough = 0.32;
    shine = 0.55;
    base *= 0.88 + 0.24 * g.r;
    float seam = smoothstep(0.0, 0.03, abs(fract(o.y * 0.9) - 0.5));
    base *= mix(1.0, 0.72 + 0.28 * seam, near);
    high = seam * 0.008 + h.r * 0.004;
  } else if (mat == 8) {
    rough = 0.06;
    shine = 1.0;
    glow = v_extra.b * 0.5;
  } else if (mat == 9) {
    float weave = 0.93 + 0.07 * sin(uv.x * 150.0) * sin(uv.y * 150.0) * near;
    base *= weave * (0.82 + 0.34 * g.r);
    high = g.g * 0.06;
    wrap = 0.3;
  } else if (mat == 10) {
    wrap = 0.35;
    shine = 0.05;
    rough = 0.6;
  } else if (mat == 11) {
    glow = 1.0;
  } else if (mat == 12) {
    base *= 0.86 + 0.22 * g.r + 0.06 * h.g * near;
    base *= mix(0.80, 1.0, smoothstep(0.0, 0.6, o.y + g.g * 0.4));
    high = h.r * 0.010 + g.b * 0.012;
    if (u_fine.x > 0.5) {
      // คราบน้ำไหลและปูนกะเทาะ
      float streak = grit(vec2(uv.x * 1.3, uv.y * 0.09)).b;
      base *= 1.0 - 0.20 * smoothstep(0.52, 0.72, streak) * near;
      float chip = smoothstep(0.70, 0.78, grit(uv * 0.41 + 0.2).r);
      base = mix(base, base * vec3(0.80, 0.70, 0.60), chip * 0.35 * near);
      high -= chip * 0.010;
    }
  } else if (mat == 13) {
    vec2 b = uv * vec2(2.4, 1.9);
    vec2 f = fract(b), id = floor(b);
    float pane = step(0.10, f.x) * step(f.x, 0.90) * step(0.16, f.y) * step(f.y, 0.86);
    float wide = 1.0 - smoothstep(0.10, 0.5, foot * 2.4);
    float lamp = step(0.62, hash1(id + floor(o.y * 0.01)));
    vec3 warm = mix(vec3(1.0, 0.72, 0.36), vec3(0.45, 0.85, 1.0), step(0.86, hash1(id + 9.0)));
    glow = pane * lamp * 0.55 * wide + 0.10 * (1.0 - wide);
    base = mix(base * 0.42, mix(base, warm, glow > 0.2 ? 0.85 : 0.0), mix(0.6, pane, wide));
    high = -pane * 0.03 * wide;
    rough = 0.16;
    shine = 0.7;
  } else if (mat == 15) {
    float crack = smoothstep(0.42, 0.54, grit(o.xz * 0.31 + o.y * 0.21).b);
    base *= (0.70 + 0.5 * g.r) * mix(1.0, 0.78 + 0.3 * h.g, near) * (0.82 + 0.18 * crack);
    float moss = smoothstep(0.5, 0.9, n.y) * smoothstep(0.50, 0.62, grit(v_pos.xz * 0.9).g) * (1.0 - step(0.5, u_season.w));
    base = mix(base, vec3(0.16, 0.26, 0.07), moss * 0.55);
    high = g.r * 0.12 + h.g * 0.05 - crack * 0.03;
  } else {
    base *= 0.94 + 0.12 * g.r;
    shine = 0.06;
    rough = 0.5;
  }

  if (u_fine.x > 0.5 && mat != 14 && mat != 11 && mat != 10 && mat != 8) {
    float size = length(dFdx(v_pos)) / max(length(dFdx(o)), 1e-6);
    n = emboss(n, v_pos, high * size * near);
  }
  // หิมะเกาะด้านบน
  float snow = max(v_extra.a, u_season.x * step(mat == 11 ? 2.0 : 0.0, 1.0));
  if (snow > 0.0 && mat != 11 && mat != 10) {
    float cover = smoothstep(0.30, 0.62, n.y + (grit(v_pos.xz * 1.3).r - 0.5) * 0.7 + snow * 0.25 - 0.12);
    if (mat == 14 || mat == 1) cover *= 0.85 * v_uv.y + 0.15;
    base = mix(base, vec3(0.82, 0.88, 0.95), cover * snow * 0.94);
    shine *= 1.0 - cover;
  }
  base = mix(base, vec3(0.02, 0.016, 0.014), v_tint.a * 0.9 * step(0.5, float(mat != 11)));

  vec3 light = glow_from(n, v_pos, v_ao, wrap);
  vec3 eye = normalize(u_eye.xyz - bend(v_pos));
  vec3 c = base * light;
  if (wrap > 0.4) {
    // แดดส่องทะลุใบไม้
    float through = pow(clamp(dot(-eye, u_sun.xyz), 0.0, 1.0), 3.0) * 0.6 + 0.10;
    c += base * u_day.rgb * vec3(1.05, 1.15, 0.5) * through * v_ao * 0.5;
  }
  if (shine > 0.0) {
    vec3 half_way = normalize(eye + u_sun.xyz);
    float power = mix(220.0, 8.0, rough);
    float spec = pow(clamp(dot(n, half_way), 0.0, 1.0), power) * (power + 8.0) * 0.025;
    float fresnel = 0.05 + 0.95 * pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 5.0);
    vec3 r = reflect(-eye, n);
    vec3 env = mirror(r) * smoothstep(-0.5, 0.2, r.y);
    if (mat == 8 && u_fine.x > 0.5) fresnel = max(fresnel, 0.24);
    float metal = mat == 7 ? 0.7 : 0.0;
    vec3 tint = mix(vec3(1.0), base * 1.6, metal);
    c = c * (1.0 - metal * 0.45) + (env * max(fresnel, metal * 0.5) + u_day.rgb * spec * 0.6) * shine * tint * v_ao;
  }
  c += base * glow * (mat == 11 ? 2.4 : 2.8);
  // ขอบสว่างบางๆ ให้รูปทรงแยกจากพื้น
  float rim = pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 4.0) * clamp(n.y + 0.4, 0.0, 1.0);
  c += skyward(n) * rim * 0.10 * v_ao;
  color = vec4(tone(air(c, bend(v_pos))), glow * 0.8);
}"#;

pub const TERRAIN_VERTEX: &str = r#"
layout(location=0) in vec3 a_grid;   // x y 0..1, 1 คือชายที่พับลง
layout(location=1) in vec3 i_patch;  // มุม x y, ขนาด
#ifdef SHADOW
uniform mat4 u_light;
#endif
out vec3 v_pos;
void main() {
  vec2 p = i_patch.xy + a_grid.xy * i_patch.z;
  float h = groundAt(p);
  vec3 w = vec3(p.x, h - a_grid.z * i_patch.z * 0.12, p.y);
  v_pos = w;
#ifdef SHADOW
  gl_Position = u_light * vec4(w, 1.0);
#else
  gl_Position = u_view * vec4(bend(w), 1.0);
#endif
}"#;

pub const NOTHING: &str = "void main() {}";

pub const TERRAIN_FRAGMENT: &str = r#"
in vec3 v_pos;
uniform highp usampler2D u_land;    // ชนิดพื้นที่ | การใช้ที่ดิน<<4, ความอุดม+128, ต้นไม้, ทิศน้ำ
uniform sampler2D u_owner;          // สีอาณาจักร, หมายเลข
uniform vec4 u_brush;               // x y รัศมี ชนิด (0 ไม่มี 1 ใช้ได้ 2 ใช้ไม่ได้)
uniform float u_borders;
out vec4 color;
const ivec2 CELLS = ivec2(320, 200);
const vec2 DIR[8] = vec2[8](vec2(1,0),vec2(1,1),vec2(0,1),vec2(-1,1),vec2(-1,0),vec2(-1,-1),vec2(0,-1),vec2(1,-1));

ivec2 inside(ivec2 t) { return clamp(t, ivec2(0), CELLS - 1); }
float cellHash(ivec2 p) {
  uint h = uint(p.x) * 374761393u + uint(p.y) * 668265263u;
  h = (h ^ (h >> 13)) * 1274126177u;
  return float((h ^ (h >> 16)) & 0xffffffu) / 16777215.0;
}
float segment(vec2 p, vec2 a, vec2 b) {
  vec2 d = b - a;
  return length(p - a - d * clamp(dot(p - a, d) / max(dot(d, d), 1e-4), 0.0, 1.0));
}
vec2 heart(ivec2 t) { return vec2(t) + 0.5 + (vec2(cellHash(t), cellHash(t + 91)) - 0.5) * 0.5; }

vec3 soil(uint biome, float a) {
  if (biome == 2u) return mix(vec3(0.095,0.270,0.030), vec3(0.205,0.360,0.042), a);
  if (biome == 3u) return mix(vec3(0.470,0.400,0.110), vec3(0.600,0.500,0.170), a);
  if (biome == 4u) return mix(vec3(0.760,0.540,0.250), vec3(0.840,0.640,0.340), a);
  if (biome == 5u) return mix(vec3(0.062,0.190,0.028), vec3(0.130,0.260,0.038), a);
  if (biome == 6u) return mix(vec3(0.050,0.200,0.040), vec3(0.110,0.280,0.045), a);
  if (biome == 7u) return mix(vec3(0.110,0.220,0.085), vec3(0.190,0.290,0.110), a);
  if (biome == 8u) return mix(vec3(0.330,0.330,0.210), vec3(0.430,0.420,0.280), a);
  if (biome == 9u) return mix(vec3(0.760,0.830,0.900), vec3(0.860,0.910,0.950), a);
  if (biome == 10u) return mix(vec3(0.165,0.250,0.060), vec3(0.260,0.310,0.090), a);
  return mix(vec3(0.230,0.200,0.180), vec3(0.330,0.300,0.270), a);
}

void main() {
  vec2 p = v_pos.xz;
  float px = length(fwidth(p)) + 1e-5;
  float close = 1.0 - smoothstep(0.012, 0.06, px);
  float time = u_day.w;
  vec4 broad = grit(p * 0.031), mid = grit(p * 0.17 + 0.3), fine = grit(p * 1.1), tiny = grit(p * 5.3);
  float depth = depthAt(p);
  float e = 0.36;
  vec3 slope = normalize(vec3(depthAt(p - vec2(e, 0.0)) - depthAt(p + vec2(e, 0.0)), 2.0 * e, depthAt(p - vec2(0.0, e)) - depthAt(p + vec2(0.0, e))));
  vec3 eye = normalize(u_eye.xyz - bend(v_pos));
  vec3 c;
  float glow = 0.0;
  bool lava = u_season.w > 1.5 && u_season.w < 2.5, icy = u_season.w > 0.5 && u_season.w < 1.5;
  float edge = depth + (mid.r - 0.5) * 0.035;

  if (edge <= 0.0) {
    float deep = -depth;
    vec2 q = p * 0.42;
    float ripple = clamp(1.0 - px * 1.8, 0.0, 1.0);
    vec2 a = grit(q + vec2(time * 0.016, time * 0.009)).rg - 0.5, b = grit(q * 2.7 - vec2(time * 0.021, -time * 0.015)).gb - 0.5;
    vec2 s = grit(p * 3.1 + vec2(time * 0.05, 0.0)).br - 0.5;
    vec2 tilt = a * 0.55 + b * 0.4 + s * 0.22 * close;
    if (u_fine.x > 0.5) {
      vec2 w1 = grit(p * 0.83 + vec2(time * 0.031, -time * 0.012)).gr - 0.5, w2 = grit(p * 7.7 - vec2(time * 0.09, time * 0.07)).rb - 0.5;
      tilt += w1 * 0.42 + w2 * 0.20 * close;
    }
    vec3 n = normalize(vec3(tilt * ripple * 0.75, 1.0).xzy);
    float shore = deep + (fine.r - 0.5) * 0.10;
    if (lava) {
      vec2 flow = p * 0.09 + vec2(time * 0.004, time * 0.0024);
      float crust = abs(grit(flow).r - 0.5) * 1.6 + abs(grit(flow * 2.9 + 0.4).g - 0.5) * 0.9;
      float heat = 1.0 - smoothstep(0.03, 0.30, crust);
      heat = max(heat, (1.0 - smoothstep(0.0, 0.16, shore)) * (0.85 + 0.15 * sin(time * 1.4 + mid.g * 9.0)));
      vec3 rock = vec3(0.045, 0.020, 0.018) * (0.7 + 0.9 * fine.r) * glow_from(normalize(vec3(a.x, 0.8, a.y)), v_pos, 1.0, 0.1);
      vec3 melt = mix(vec3(0.75, 0.07, 0.01), vec3(1.9, 0.72, 0.13), smoothstep(0.35, 1.0, heat));
      c = mix(rock, melt, smoothstep(0.08, 0.5, heat));
      glow = smoothstep(0.3, 0.9, heat);
    } else {
      vec3 teal = vec3(0.060, 0.430, 0.440), sea = vec3(0.012, 0.135, 0.290), abyss = vec3(0.006, 0.048, 0.150);
      if (u_season.w > 2.5) { teal = vec3(0.070, 0.560, 0.480); sea = vec3(0.010, 0.220, 0.330); }
      if (icy) { teal = vec3(0.250, 0.480, 0.580); sea = vec3(0.050, 0.180, 0.330); }
      vec3 body = mix(teal, sea, smoothstep(0.05, 0.9, deep + broad.r * 0.2));
      body = mix(body, abyss, smoothstep(0.9, 2.9, deep));
      body = mix(vec3(0.52, 0.52, 0.36), body, smoothstep(-0.02, 0.22, deep));
      float lit = sunlight(v_pos, 1.0) * cloudShade(p);
      float fresnel = 0.03 + 0.97 * pow(1.0 - clamp(dot(n, eye), 0.0, 1.0), 5.0);
      vec3 r = reflect(-eye, n);
      vec3 env = mirror(vec3(r.x, abs(r.y), r.z));
      if (u_fine.x > 0.5 && !icy) {
        // แสงหักเหเป็นลายบนพื้นทรายน้ำตื้น
        float net = 1.0 - abs(grit(p * 0.95 + time * 0.012).r - grit(p * 1.07 - time * 0.010).g) * 5.0;
        body += vec3(0.30, 0.42, 0.34) * pow(clamp(net, 0.0, 1.0), 5.0) * (1.0 - smoothstep(0.05, 0.75, deep)) * lit * ripple * 0.55;
      }
      c = body * (skyward(vec3(0.0, 1.0, 0.0)) * 0.5 + u_day.rgb * 0.62 * lit);
      c = mix(c, env, clamp(fresnel, 0.0, 0.85));
      float spec = pow(clamp(dot(n, normalize(eye + u_sun.xyz)), 0.0, 1.0), 420.0);
      c += u_day.rgb * spec * 5.0 * lit * ripple;
      // ฟองคลื่นวิ่งเข้าฝั่ง
      float wave = fract(shore * 3.4 + time * 0.13 + mid.g * 0.9);
      float foam = smoothstep(0.74, 0.96, wave) * (1.0 - smoothstep(0.02, 0.46, shore)) * smoothstep(0.34, 0.6, fine.g + tiny.r * 0.3);
      foam = max(foam, 1.0 - smoothstep(0.0, 0.045, shore));
      foam = max(foam, smoothstep(0.80, 0.92, fine.r * 0.6 + b.x + 0.42) * 0.10 * close);
      vec3 white = vec3(0.86, 0.93, 0.95) * (0.45 + 0.75 * lit);
      c = mix(c, white, clamp(foam, 0.0, 1.0) * 0.86);
      float ice = icy ? 0.62 : 0.0;
      if (icy) {
        mat2 twist = mat2(0.8, 0.6, -0.6, 0.8);
        float floe = grit(p * 0.0113 + vec2(time * 0.0006, 0.0)).r * 0.46 + grit(twist * p * 0.047).b * 0.36 + mid.g * 0.18;
        float rim = smoothstep(0.545, 0.56, floe);
        c = mix(c, mix(vec3(0.42, 0.66, 0.78), vec3(0.80, 0.90, 0.96) * (0.5 + 0.7 * lit), smoothstep(0.56, 0.585, floe)), rim);
      }
      if (u_season.x > 0.0) {
        float sheet = (1.0 - smoothstep(0.0, 0.7, deep)) * u_season.x;
        c = mix(c, vec3(0.72, 0.85, 0.93) * (0.5 + 0.7 * lit), smoothstep(0.42, 0.5, sheet * 1.1 - mid.r * 0.5 + 0.1) * 0.9);
      }
    }
  } else {
    vec2 sway = (vec2(grit(p * 0.075).r, grit(p * 0.075 + 0.5).g) - 0.5) * 1.9 + (mid.rg - 0.5) * 1.1;
    vec2 q = p + sway;
    uvec4 land = texelFetch(u_land, inside(ivec2(floor(q))), 0);
    uint biome = max(land.r & 15u, 2u);
    // ผสมชนิดดินกับเพื่อนบ้านให้ขอบนุ่ม
    vec2 f = q - 0.5, fi = floor(f), ft = smoothstep(0.15, 0.85, f - fi);
    vec3 soils[4];
    for (int k = 0; k < 4; k++) {
      uint near_biome = max(texelFetch(u_land, inside(ivec2(fi) + ivec2(k & 1, k >> 1)), 0).r & 15u, 2u);
      soils[k] = soil(near_biome, smoothstep(0.32, 0.68, broad.g * 0.55 + mid.b * 0.45));
    }
    c = mix(mix(soils[0], soils[1], ft.x), mix(soils[2], soils[3], ft.x), ft.y);
    c *= 0.80 + 0.40 * mix(mid.r, fine.r, 0.5);
    c *= mix(1.0, 0.72 + 0.56 * tiny.g, close);
    // ดินโผล่เป็นหย่อม
    float bare = smoothstep(0.60, 0.74, mid.g * 0.6 + fine.b * 0.4) * step(float(biome), 7.5);
    c = mix(c, vec3(0.42, 0.33, 0.17) * (0.8 + 0.4 * fine.g), bare * 0.42);
    float boost = (float(land.g) - 128.0) / 100.0;
    float cliff = smoothstep(0.80, 0.58, slope.y + (fine.r - 0.5) * 0.18);
    vec3 stone = mix(vec3(0.30, 0.27, 0.25), vec3(0.44, 0.41, 0.38), fine.g) * (0.75 + 0.5 * grit(vec2(p.x + p.y, v_pos.y * 3.0) * 0.6).r);
    c = mix(c, stone, max(cliff, biome == 11u ? 0.62 : 0.0));
    bool cold = biome == 9u || biome == 11u && v_pos.y > 2.1 + (mid.r - 0.5) * 1.4;
    if (cold && !lava) c = mix(c, vec3(0.80, 0.86, 0.93), smoothstep(0.52, 0.78, slope.y + (fine.r - 0.5) * 0.3) * 0.95);
    // หาดทราย
    if (biome != 9u) {
      vec3 sand = icy ? vec3(0.62, 0.72, 0.80) : lava ? vec3(0.10, 0.07, 0.07) : vec3(0.80, 0.66, 0.40);
      float beach = 1.0 - smoothstep(0.05, 0.15, depth + (mid.b - 0.5) * 0.07);
      c = mix(c, sand * (0.82 + 0.36 * tiny.r), beach);
      c *= mix(0.62, 1.0, smoothstep(0.0, 0.035, edge));
    }

    ivec2 cell = ivec2(floor(p));
    uvec4 here = texelFetch(u_land, inside(cell), 0);
    uint use = here.r >> 4;
    bool modern = (use & 8u) == 8u;
    vec3 n = slope;
    if ((use & 1u) == 1u && cellHash(cell + 5) > 0.25) {
      vec2 g = fract(p);
      float kind = cellHash(cell);
      bool across = kind > 0.5;
      float w = (across ? g.x : g.y) * 9.0;
      float ridge = 0.5 + 0.5 * cos(w * 6.283);
      vec3 crop = kind < 0.35 ? vec3(0.78, 0.55, 0.13) : kind < 0.7 ? vec3(0.24, 0.42, 0.06) : vec3(0.36, 0.50, 0.14);
      vec3 plot = mix(vec3(0.26, 0.17, 0.09), crop * (0.72 + 0.56 * fine.r), mix(0.62, smoothstep(0.25, 0.7, ridge + (tiny.r - 0.5) * 0.5), 1.0 - smoothstep(0.03, 0.09, px)));
      vec2 rim = abs(g - 0.5) + (mid.rg - 0.5) * 0.07;
      float inside_plot = 1.0 - smoothstep(0.41, 0.45, max(rim.x, rim.y));
      c = mix(c, plot, inside_plot);
      n = normalize(n + (across ? vec3(1, 0, 0) : vec3(0, 0, 1)) * sin(w * 6.283) * 0.34 * inside_plot * close);
    }
    // ลานเมือง: ดินเหยียบ แผ่นหิน หรือแผงเรืองแสง
    float town = 0.0;
    vec2 tq = p - 0.5, ti = floor(tq), tf = smoothstep(0.0, 1.0, tq - ti);
    for (int k = 0; k < 4; k++) {
      vec2 o = vec2(k & 1, k >> 1);
      float on = float(((texelFetch(u_land, inside(ivec2(ti + o)), 0).r >> 6) & 1u));
      town += on * mix(1.0 - tf.x, tf.x, o.x) * mix(1.0 - tf.y, tf.y, o.y);
    }
    town = smoothstep(0.34, 0.62, town + (mid.r - 0.5) * 0.6);
    if (town > 0.0) {
      vec2 b = p * 5.0;
      b.x += 0.5 * mod(floor(b.y), 2.0);
      vec2 g = fract(b), id = floor(b);
      vec2 gap = min(g, 1.0 - g);
      float joint = 1.0 - smoothstep(0.02, 0.10, min(gap.x, gap.y));
      vec3 slab = modern ? vec3(0.20, 0.20, 0.25) : vec3(0.46, 0.41, 0.34);
      slab *= 0.82 + 0.3 * hash1(id) + 0.2 * (fine.r - 0.5);
      slab = mix(slab * 0.95, mix(slab, slab * 0.5, joint), 1.0 - smoothstep(0.02, 0.07, px));
      c = mix(c, slab, town * 0.92);
    }
    if (boost < 0.0) c = mix(c, mix(vec3(0.50, 0.36, 0.15), vec3(0.030, 0.022, 0.020), smoothstep(0.75, 1.0, -boost)) * (0.7 + 0.6 * fine.r), min(-boost * 1.05, 0.92));
    else c = mix(c, vec3(0.10, 0.36, 0.03) * (0.7 + 0.6 * fine.r), boost * 0.4);

    if (lava) {
      c = mix(c, (dot(c, vec3(0.34, 0.48, 0.18)) * 0.26 + 0.02) * vec3(0.84, 0.56, 0.52), 0.90);
      float vein = abs(grit(p * 0.12 + 0.6).r - 0.5) + (fine.r - 0.5) * 0.02;
      float hot = (1.0 - smoothstep(0.003, 0.012, vein)) * smoothstep(0.42, 0.62, broad.g + 0.06);
      c = mix(c, vec3(1.6, 0.42, 0.06), hot);
      glow = hot;
    }
    float frost = icy ? (biome > 6u ? 0.95 : 0.34) : 0.0;
    frost = max(frost, u_season.x);
    if (frost > 0.0) {
      float fall = mid.r * 0.55 + broad.b * 0.25 + fine.g * 0.2;
      float cover = smoothstep(0.0, 0.10, frost * 0.80 - fall + 0.06) * smoothstep(0.35, 0.65, slope.y);
      c = mix(c, vec3(0.78, 0.84, 0.92) * (0.92 + 0.14 * fine.r), cover * 0.96 * (1.0 - town * 0.45));
    }
    if (u_season.y > 0.0 && biome != 9u && biome != 4u && biome != 11u) {
      float bed = smoothstep(0.50, 0.66, broad.r * 0.5 + mid.g * 0.5);
      vec3 petal = grit(p * 0.09).b > 0.5 ? vec3(0.95, 0.30, 0.48) : vec3(0.98, 0.72, 0.12);
      c = mix(c, petal, u_season.y * bed * smoothstep(0.52, 0.62, fine.b + (tiny.b - 0.5) * close) * 0.8);
    }
    if (u_season.z > 0.0 && u_season.w < 0.5) c = mix(c, c * vec3(1.35, 0.98, 0.55), min(u_season.z * 1.1, 0.8));

    // แม่น้ำและถนน
    ivec2 near = ivec2(floor(p));
    float river = 9.0, road = 9.0;
    bool paved = (use & 2u) == 2u;
    vec2 wobble = (mid.rg - 0.5) * 0.30 + (fine.rg - 0.5) * 0.07;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
      ivec2 t = inside(near + ivec2(x, y));
      uvec4 v = texelFetch(u_land, t, 0);
      if (v.a != 255u) river = min(river, segment(p + wobble, heart(t), heart(t + ivec2(DIR[v.a & 7u]))));
      bool shortcut = x != 0 && y != 0 && ((((texelFetch(u_land, inside(near + ivec2(x, 0)), 0).r | texelFetch(u_land, inside(near + ivec2(0, y)), 0).r) >> 5) & 1u) == 1u);
      if (paved && !shortcut && (x != 0 || y != 0) && ((v.r >> 5) & 1u) == 1u) road = min(road, segment(p + (modern ? vec2(0.0) : wobble * 0.6), heart(near), heart(t)));
    }
    float wide = max(0.17, px * 0.75);
    if (road < 0.20 && river > wide) {
      float body = 1.0 - smoothstep(0.075, 0.135, road + (fine.r - 0.5) * 0.05 * float(!modern));
      if (modern) {
        c = mix(c, vec3(0.040, 0.045, 0.075), body);
        float line = 1.0 - smoothstep(0.004, 0.014 + px, abs(road - 0.098));
        float lane = (1.0 - smoothstep(0.002, 0.008 + px * 0.6, abs(road - 0.045))) * 0.35 + (1.0 - smoothstep(0.002, 0.008 + px * 0.6, road)) * 0.35;
        c = mix(c, vec3(0.05, 1.05, 0.95), clamp(line + lane * body, 0.0, 1.0));
        glow = max(glow, line * 0.8 + lane * 0.3);
      } else {
        vec3 dust = mix(vec3(0.46, 0.33, 0.18), vec3(0.62, 0.48, 0.29), fine.g) * (0.85 + 0.3 * tiny.r);
        dust *= 1.0 - 0.22 * (1.0 - smoothstep(0.0, 0.02, abs(road - 0.045))) * close;
        c = mix(c, dust, body * 0.9);
      }
    }
    vec3 up = normalize(n + vec3((fine.r - 0.5) * 0.35 + (tiny.r - 0.5) * 0.5 * close, 0.0, (fine.g - 0.5) * 0.35 + (tiny.g - 0.5) * 0.5 * close));
    if (u_fine.x > 0.5) {
      // ก้อนกรวดและเม็ดดินนูนขึ้นเมื่อมองใกล้
      vec4 crumb = grit(p * 17.0);
      float stony = smoothstep(0.62, 0.74, crumb.b) * (1.0 - smoothstep(0.004, 0.016, px));
      c = mix(c, vec3(0.40, 0.37, 0.33) * (0.7 + 0.6 * crumb.r), stony * 0.28 * (1.0 - town));
      c *= mix(1.0, 0.90 + 0.20 * crumb.g, 1.0 - smoothstep(0.004, 0.02, px));
      up = emboss(up, v_pos, (tiny.g * 0.0045 + crumb.g * 0.0008 + stony * 0.0014) * close);
    }
    float wood = float(land.b) / 255.0;
    // ป่ามองไกลเป็นพื้นเข้ม
    c *= 1.0 - 0.34 * wood * smoothstep(0.02, 0.12, px);
    if (river < wide + 0.10) {
      float in_water = 1.0 - smoothstep(wide - 0.015, wide + 0.01, river);
      c = mix(c, c * vec3(0.52, 0.46, 0.36), 1.0 - smoothstep(wide, wide + 0.10, river));
      c *= glow > 0.0 ? vec3(1.0) : glow_from(up, v_pos, 0.92, 0.0);
      vec2 rip = grit(p * 2.1 - vec2(time * 0.06, time * 0.045)).rg - 0.5;
      vec3 wn = normalize(vec3(rip.x * 0.5, 1.0, rip.y * 0.5));
      float fresnel = 0.05 + 0.95 * pow(1.0 - clamp(dot(wn, eye), 0.0, 1.0), 5.0);
      vec3 flow = lava ? vec3(1.15, 0.27, 0.035) : icy || u_season.x > 0.6 ? vec3(0.50, 0.70, 0.80) : mix(vec3(0.06, 0.34, 0.42), vec3(0.02, 0.20, 0.34), 1.0 - river / wide);
      if (!lava) {
        flow *= 0.45 + 0.75 * sunlight(v_pos, 1.0);
        flow = mix(flow, mix(u_low.rgb, u_high.rgb, 0.6), fresnel * 0.8);
        flow += u_day.rgb * pow(clamp(dot(wn, normalize(eye + u_sun.xyz)), 0.0, 1.0), 260.0) * 2.5;
        flow = mix(flow, vec3(0.85, 0.92, 0.94), smoothstep(0.62, 0.74, grit(p * 1.7 - time * 0.05).b) * 0.35);
      } else glow = max(glow, in_water);
      c = mix(c, flow, in_water);
    } else c *= mix(glow_from(up, v_pos, 1.0 - 0.18 * wood, 0.0), vec3(1.0), clamp(glow, 0.0, 1.0));

    // เขตแดน: แถบสีอาณาจักรทอดบนพื้น
    if (u_borders > 0.0) {
      vec2 b = p + (vec2(grit(p * 0.05).r, grit(p * 0.05 + 0.4).g) - 0.5) * 2.0;
      vec4 mine = texelFetch(u_owner, inside(ivec2(floor(b))), 0);
      if (mine.a > 0.0) {
        float w = max(0.035, px * 1.3);
        float line = 0.0, inner = 0.0;
        for (int i = 0; i < 8; i++) {
          vec2 d = DIR[i] * ((i & 1) == 1 ? 0.71 : 1.0);
          line = max(line, float(texelFetch(u_owner, inside(ivec2(floor(b + d * w))), 0).a != mine.a));
          inner += float(texelFetch(u_owner, inside(ivec2(floor(b + d * (w * 2.0 + 0.40)))), 0).a != mine.a) * 0.125;
        }
        vec3 tint = linear(mine.rgb);
        float dash = step(0.3, fract((p.x + p.y) * min(1.2, 0.12 / px)));
        float away = smoothstep(0.012, 0.07, px);
        c = mix(c, tint * 0.9, clamp(inner * mix(0.14, 0.55, away) + smoothstep(0.03, 0.14, px) * 0.26, 0.0, 0.6));
        c = mix(c, tint * 1.25, line * mix(0.72 * dash, 0.25 + 0.7 * dash, away));
      }
    }
  }
  if (u_brush.w > 0.0) {
    float r = length(p - u_brush.xy);
    float w = max(u_brush.z * 0.02, px * 1.4);
    float dash = step(0.35, fract(atan(p.y - u_brush.y, p.x - u_brush.x) * 4.0 + time * 0.4));
    vec3 ring = u_brush.w > 1.5 ? vec3(1.0, 0.16, 0.08) : vec3(1.0, 0.80, 0.26);
    float on = (1.0 - smoothstep(w * 0.6, w, abs(r - u_brush.z))) * dash;
    c = mix(c, ring, step(r, u_brush.z) * (0.06 + 0.10 * smoothstep(0.6, 1.0, r / u_brush.z)));
    c = mix(c, ring * 1.3, on);
    glow = max(glow, on * 0.5);
  }
  color = vec4(tone(air(c, bend(v_pos))), clamp(glow, 0.0, 1.0) * 0.8);
}"#;

pub const SCREEN_VERTEX: &str = r#"
out vec2 v_uv;
void main() {
  vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0;
  v_uv = p * 0.5 + 0.5;
  gl_Position = vec4(p, 1.0, 1.0);
}"#;

pub const SKY_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform mat4 u_back;
out vec4 color;
void main() {
  vec4 q = u_back * vec4(v_uv * 2.0 - 1.0, 1.0, 1.0);
  vec3 d = normalize(q.xyz / q.w - u_eye.xyz);
  // มุมเหนือขอบฟ้าที่โค้งลงไป
  float dip = -sqrt(2.0 * u_eye.y / (u_eye.y + 0.5 / u_aim.w));
  float up = d.y - dip;
  float space = smoothstep(18.0, 120.0, u_eye.w);
  vec3 c = mix(u_low.rgb, u_high.rgb, pow(clamp(up * mix(1.9, 4.5, space), 0.0, 1.0), 0.60));
  c = mix(c, u_high.rgb * u_high.rgb * 0.5, smoothstep(0.35, 1.2, up));
  vec3 dark = vec3(0.004, 0.006, 0.018);
  c = mix(c, dark, space * smoothstep(0.03, 0.34, up));
  float sun = clamp(dot(d, u_sun.xyz), 0.0, 1.0);
  c += u_day.rgb * (pow(sun, 900.0) * 3.0 + pow(sun, 24.0) * 0.16 + pow(sun, 5.0) * 0.07) * (1.0 - u_sun.w);
  float glow = pow(sun, 900.0);
  vec2 w = d.xz / (abs(d.y - dip) + 0.24);
  float t = u_day.w;
  // เมฆลอยเหนือขอบฟ้า
  float puff = grit(w * 0.055 + vec2(t * 0.0008, 0.0)).r * 0.56 + grit(w * 0.17 + vec2(t * 0.0016, 0.3)).g * 0.28 + grit(w * 0.5 + 0.2).b * 0.16;
  float cover = smoothstep(0.56, 0.70, puff) * smoothstep(0.02, 0.20, up) * (1.0 - space);
  float shade = smoothstep(0.58, 0.82, puff);
  vec3 cloud = mix(vec3(0.95, 0.97, 1.0), u_high.rgb * 0.8 + 0.18, shade * 0.6) * (0.75 + 0.35 * u_day.r);
  if (u_season.w > 1.5 && u_season.w < 2.5) cloud *= vec3(0.55, 0.34, 0.30);
  c = mix(c, cloud, cover * 0.85);
  // ดาวและวงแหวน
  float star = pow(grit(d.xz * 2.7 + d.y * 1.3).b, 22.0) * 260.0 * step(0.93, hash1(floor(d.xy * 380.0) + floor(d.z * 380.0)));
  c += vec3(0.9, 0.95, 1.0) * clamp(star, 0.0, 1.0) * max(space * smoothstep(0.1, 0.3, up), u_season.w > 0.5 && u_season.w < 2.5 ? 0.5 * smoothstep(0.3, 0.7, up) : 0.0);
  if (u_season.w > 0.5 && u_season.w < 1.5) {
    vec3 axis = normalize(vec3(0.55, 0.62, 0.56));
    float a = dot(d, axis);
    float band = smoothstep(0.012, 0.03, a + 0.10) * (1.0 - smoothstep(0.10, 0.12, a + 0.04)) * (0.55 + 0.6 * grit(vec2(a * 2.6, 0.5)).r);
    c = mix(c, vec3(0.93, 0.92, 0.95), band * 0.42 * smoothstep(0.0, 0.12, up));
  }
  if (u_sun.w > 0.0) {
    // ตะวันถูกบัง: จานดำมีโคโรนา
    float moon = smoothstep(0.9975, 0.9981, sun);
    float ring = pow(sun, 260.0) * 1.8;
    c = mix(c, c + vec3(1.0, 0.72, 0.36) * ring * 3.0, u_sun.w);
    c = mix(c, vec3(0.0), moon * u_sun.w);
    glow = max(glow, ring * u_sun.w * (1.0 - moon));
  }
  color = vec4(tone(c), clamp(glow, 0.0, 1.0));
}"#;

pub const SPRITE_VERTEX: &str = r#"
layout(location=0) in vec2 a_place;
layout(location=1) in vec2 a_size;   // ขนาด, ความสูงจากพื้น
layout(location=2) in vec4 a_uv;
layout(location=3) in vec4 a_tint;
layout(location=4) in vec4 a_extra;  // ความทึบ, เอียง, กลับซ้ายขวา, จุดยึด
uniform vec3 u_side;
uniform vec3 u_top;
out vec2 v_uv;
flat out vec4 v_tint;
flat out float v_fade;
void main() {
  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);
  vec2 size = a_uv.zw / 16.0 * a_size.x;
  vec2 q = vec2((c.x - 0.5) * size.x, (c.y - a_extra.w) * size.y);
  float turn = (a_extra.y - 0.5) * 6.2831 * step(0.001, a_extra.y);
  q = vec2(q.x * cos(turn) - q.y * sin(turn), q.x * sin(turn) + q.y * cos(turn));
  vec3 w = bend(vec3(a_place.x, groundAt(a_place) + a_size.y, a_place.y));
  w += u_side * q.x + u_top * q.y;
  // ดันเข้าหากล้องเล็กน้อย ควันจึงไม่ถูกพื้นตัดเป็นเส้น
  w += normalize(u_eye.xyz - w) * min(size.y * 0.5, 0.6) * step(0.4, a_extra.w);
  gl_Position = u_view * vec4(w, 1.0);
  float cx = a_extra.z > 0.5 ? 1.0 - c.x : c.x;
  v_uv = (a_uv.xy + vec2(cx, 1.0 - c.y) * a_uv.zw) / 1024.0;
  v_tint = a_tint;
  v_fade = a_extra.x;
}"#;

pub const SPRITE_FRAGMENT: &str = r#"
in vec2 v_uv;
flat in vec4 v_tint;
flat in float v_fade;
uniform sampler2D u_art;
uniform float u_bright;
out vec4 color;
void main() {
  vec4 t = texture(u_art, v_uv);
  vec3 c = t.rgb * v_tint.rgb * (1.0 - u_sun.w * 0.6 * (1.0 - u_bright));
  float a = t.a * v_fade;
  if (a < 0.004) discard;
  // แสงซ้อนกันหลายดวง ลดแต่ละดวงลงไม่ให้ขาวทั้งจอ
  color = vec4(c * a * mix(1.0, 0.52, u_bright), a * mix(1.0, 0.22, u_bright));
}"#;

/// ย่อภาพส่วนที่เรืองแสง
pub const SHRINK_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform sampler2D u_image;
uniform vec3 u_step;  // ขนาดพิกเซล, 1 ถ้าเป็นรอบแรก
out vec4 color;
vec3 take(vec2 o) {
  vec4 t = texture(u_image, v_uv + o * u_step.xy);
  if (u_step.z < 0.5) return t.rgb;
  float l = max(t.r, max(t.g, t.b));
  return t.rgb * (t.a + 0.35 * smoothstep(0.93, 1.0, l));
}
void main() {
  vec3 c = take(vec2(0.0)) * 4.0 + take(vec2(1.0)) + take(vec2(-1.0)) + take(vec2(1.0, -1.0)) + take(vec2(-1.0, 1.0));
  color = vec4(c / 8.0, 1.0);
}"#;

pub const GROW_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform sampler2D u_image;
uniform vec3 u_step;
out vec4 color;
void main() {
  vec3 c = vec3(0.0);
  for (int k = 0; k < 8; k++) {
    float a = float(k) * 0.7854;
    c += texture(u_image, v_uv + vec2(cos(a), sin(a)) * u_step.xy * 1.5).rgb;
  }
  color = vec4(c / 8.0 * u_step.z, 1.0);
}"#;

pub const FINISH_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform sampler2D u_image;
uniform sampler2D u_glare;
uniform sampler2D u_corner;
uniform highp sampler2D u_depth;
uniform vec4 u_near;  // ระนาบใกล้ ไกล, 1 ถ้ามีเงาซอก
out vec4 color;
float away(vec2 uv) { float z = texture(u_depth, uv).r * 2.0 - 1.0; return 2.0 * u_near.x * u_near.y / (u_near.y + u_near.x - z * (u_near.y - u_near.x)); }
void main() {
  vec3 c = texture(u_image, v_uv).rgb;
  if (u_near.z > 0.5) {
    vec2 px = 1.0 / vec2(textureSize(u_image, 0));
    float here = away(v_uv), sum = 0.0, all = 0.0;
    for (int y = -2; y <= 2; y++) for (int x = -2; x <= 2; x++) {
      vec2 q = v_uv + vec2(x, y) * px;
      float w = exp(-abs(away(q) - here) / here * 60.0) + 1e-4;
      sum += texture(u_corner, q).r * w;
      all += w;
    }
    float open = sum / all;
    c *= mix(vec3(0.34, 0.33, 0.42), vec3(1.0), open);
    // คมขึ้นเล็กน้อยหลังย่อจากภาพใหญ่
    vec3 soft = (texture(u_image, v_uv + vec2(px.x, 0.0)).rgb + texture(u_image, v_uv - vec2(px.x, 0.0)).rgb + texture(u_image, v_uv + vec2(0.0, px.y)).rgb + texture(u_image, v_uv - vec2(0.0, px.y)).rgb) * 0.25;
    c = clamp(c + (texture(u_image, v_uv).rgb - soft) * 0.22, 0.0, 1.0);
  }
  vec3 b = texture(u_glare, v_uv).rgb;
  c = 1.0 - (1.0 - c) * (1.0 - min(b * 0.85, 0.95));
  vec2 d = v_uv - 0.5;
  c *= 1.0 - dot(d, d) * 0.36;
  c = mix(c, vec3(1.0, 0.98, 0.9), u_low.w);
  c += (hash1(gl_FragCoord.xy + fract(u_day.w)) - 0.5) / 255.0;
  color = vec4(c, 1.0);
}"#;

/// เงาในซอก: วัดว่ารอบจุดนั้นมีของบังฟ้ามากเพียงใดจากภาพความลึก
pub const CORNER_FRAGMENT: &str = r#"
in vec2 v_uv;
uniform highp sampler2D u_depth;
uniform mat4 u_back;
out vec4 color;
vec3 spot(vec2 uv) {
  vec4 q = u_back * vec4(vec3(uv, texture(u_depth, uv).r) * 2.0 - 1.0, 1.0);
  return q.xyz / q.w;
}
void main() {
  color = vec4(1.0);
  if (texture(u_depth, v_uv).r >= 1.0) return;
  vec2 px = 1.0 / vec2(textureSize(u_depth, 0));
  vec3 p = spot(v_uv);
  float dist = length(p - u_eye.xyz), far = dist / u_eye.w;
  if (far > 3.2) return;
  vec3 r = spot(v_uv + vec2(px.x, 0.0)) - p, l = p - spot(v_uv - vec2(px.x, 0.0));
  vec3 t = spot(v_uv + vec2(0.0, px.y)) - p, b = p - spot(v_uv - vec2(0.0, px.y));
  vec3 n = normalize(cross(dot(r, r) < dot(l, l) ? r : l, dot(t, t) < dot(b, b) ? t : b));
  float reach = clamp(dist * 0.040, 0.05, 0.9);
  float turn = 6.2832 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
  vec3 side = normalize(abs(n.y) < 0.9 ? cross(n, vec3(0, 1, 0)) : cross(n, vec3(1, 0, 0))), up = cross(n, side);
  float sum = 0.0;
  const int N = 16;
  for (int i = 0; i < N; i++) {
    float f = (float(i) + 0.5) / float(N), a = turn + float(i) * 2.39996;
    float tall = 1.0 - fract(float(i) * 0.618);
    vec3 d = (side * cos(a) + up * sin(a)) * sqrt(1.0 - tall * tall * 0.9) + n * (0.12 + tall * 0.88);
    vec3 s = p + n * reach * 0.04 + d * reach * (0.08 + 0.92 * f * f);
    vec4 q = u_view * vec4(s, 1.0);
    float gap = length(s - u_eye.xyz) - length(spot(q.xy / q.w * 0.5 + 0.5) - u_eye.xyz);
    sum += step(reach * 0.03, gap) * smoothstep(reach * 2.2, reach * 0.6, gap);
  }
  float open = 1.0 - sum / float(N);
  color = vec4(vec3(mix(pow(clamp(open * 1.08, 0.0, 1.0), 1.5), 1.0, smoothstep(1.6, 3.2, far))), 1.0);
}"#;

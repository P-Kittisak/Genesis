//! พื้นโลก: ทะเล แผ่นดิน แม่น้ำ ไร่นา ถนน และเขตแดน วาดด้วย shader เดียวจากข้อมูลแผนที่

use crate::gl::{self, Gl, bytes};
use glow::HasContext;
use gw_view::Camera;
use gw_world::World;
use gw_world::map::{H, W};

const VERTEX: &str = r#"
void main() {
  vec2 p = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0;
  gl_Position = vec4(p, 0.999, 1.0);
}"#;

const FRAGMENT: &str = r#"
uniform highp sampler2D u_height;   // ความสูง
uniform highp usampler2D u_land;    // ชนิดพื้นที่ | การใช้ที่ดิน<<4, ความอุดม+128, ต้นไม้, ทิศน้ำ
uniform sampler2D u_owner;          // สีอาณาจักร, หมายเลข
uniform vec4 u_cam;                 // มุมซ้ายบน x y, ช่องต่อพิกเซล, ความสูงจอ
uniform float u_time;
uniform vec4 u_brush;               // x y รัศมี ชนิด (0 ไม่มี 1 ใช้ได้ 2 ใช้ไม่ได้)
uniform float u_borders;
uniform vec4 u_sky;                 // หิมะ, ดอกไม้, โลกร้อน, ดาว (0 เขียว 1 น้ำแข็ง 2 ลาวา 3 สมุทร)
out vec4 color;

const float SEA = 0.4;
const ivec2 SIZE = ivec2(320, 200);
const vec2 DIR[8] = vec2[8](vec2(1,0),vec2(1,1),vec2(0,1),vec2(-1,1),vec2(-1,0),vec2(-1,-1),vec2(0,-1),vec2(1,-1));

float hash(ivec2 p) {
  uint h = uint(p.x) * 374761393u + uint(p.y) * 668265263u;
  h = (h ^ (h >> 13)) * 1274126177u;
  return float((h ^ (h >> 16)) & 0xffffffu) / 16777215.0;
}
float noise(vec2 p) {
  ivec2 i = ivec2(floor(p));
  vec2 f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + ivec2(1,0)), f.x), mix(hash(i + ivec2(0,1)), hash(i + ivec2(1,1)), f.x), f.y);
}
ivec2 inside(ivec2 t) { return clamp(t, ivec2(0), SIZE - 1); }
float height(vec2 p) {
  p -= 0.5;
  ivec2 i = ivec2(floor(p));
  vec2 f = fract(p);
  float a = texelFetch(u_height, inside(i), 0).r, b = texelFetch(u_height, inside(i + ivec2(1,0)), 0).r;
  float c = texelFetch(u_height, inside(i + ivec2(0,1)), 0).r, d = texelFetch(u_height, inside(i + ivec2(1,1)), 0).r;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
float segment(vec2 p, vec2 a, vec2 b) {
  vec2 d = b - a;
  return length(p - a - d * clamp(dot(p - a, d) / dot(d, d), 0.0, 1.0));
}
vec2 heart(ivec2 t) { return vec2(t) + 0.5 + (vec2(hash(t), hash(t + 91)) - 0.5) * 0.5; }

vec3 ground(uint biome, float grain, float patchy) {
  vec3 a, b;
  if (biome == 2u) { a = vec3(0.486,0.678,0.306); b = vec3(0.427,0.627,0.286); }        // ทุ่งหญ้า
  else if (biome == 3u) { a = vec3(0.725,0.690,0.353); b = vec3(0.678,0.627,0.318); }   // สะวันนา
  else if (biome == 4u) { a = vec3(0.902,0.796,0.541); b = vec3(0.867,0.737,0.471); }   // ทะเลทราย
  else if (biome == 5u) { a = vec3(0.365,0.565,0.275); b = vec3(0.318,0.514,0.263); }   // ป่าไม้
  else if (biome == 6u) { a = vec3(0.267,0.518,0.255); b = vec3(0.220,0.463,0.247); }   // ป่าฝน
  else if (biome == 7u) { a = vec3(0.392,0.545,0.392); b = vec3(0.341,0.494,0.376); }   // ป่าสน
  else if (biome == 8u) { a = vec3(0.627,0.627,0.522); b = vec3(0.576,0.588,0.506); }   // ทุนดรา
  else if (biome == 9u) { a = vec3(0.914,0.937,0.957); b = vec3(0.847,0.890,0.929); }   // หิมะ
  else if (biome == 10u) { a = vec3(0.565,0.604,0.376); b = vec3(0.506,0.541,0.353); }  // เนินเขา
  else { a = vec3(0.541,0.514,0.494); b = vec3(0.471,0.447,0.443); }                    // ภูเขา
  return mix(a, b, step(0.5, patchy)) * (0.965 + 0.07 * step(0.62, grain) - 0.05 * step(grain, 0.16));
}

void main() {
  float px = u_cam.z;
  vec2 raw = u_cam.xy + vec2(gl_FragCoord.x, u_cam.w - gl_FragCoord.y) * px;
  // ซูมใกล้: ล็อกเป็นพิกเซลใหญ่ 16 ต่อช่อง ซูมไกล: ใช้ความละเอียดจอ
  float fine = 1.0 / max(1.0 / 16.0, px);
  vec2 p = (floor(raw * fine) + 0.5) / fine;
  vec2 bend = vec2(noise(p * 1.9), noise(p * 1.9 + 40.0)) - 0.5;
  bend += (vec2(noise(p * 5.0 + 11.0), noise(p * 5.0 + 70.0)) - 0.5) * 0.4;
  vec2 q = p + bend * 0.85;
  ivec2 tile = inside(ivec2(floor(q)));
  uvec4 land = texelFetch(u_land, tile, 0);
  float e = height(q);
  float grain = hash(ivec2(floor(p * 16.0)));
  grain = mix(grain, 0.4, clamp(px * 10.0 - 0.6, 0.0, 1.0));
  float patchy = noise(p * 1.3 + 7.0);
  vec3 c;

  if (e <= SEA) {
    float deep = (SEA - e) / SEA + (patchy - 0.5) * 0.05;
    float swell = noise(p * vec2(0.9, 1.6) + vec2(u_time * 0.22, -u_time * 0.1));
    vec3 abyss = vec3(0.118,0.243,0.427), open = vec3(0.157,0.341,0.541), shelf = vec3(0.224,0.482,0.647), lagoon = vec3(0.380,0.690,0.741);
    c = deep > 0.42 ? abyss : deep > 0.22 ? open : deep > 0.07 ? shelf : lagoon;
    c = mix(c, deep > 0.42 ? open : deep > 0.22 ? shelf : lagoon, 0.22 * step(0.6, swell));
    float glint = noise(p * vec2(2.2, 7.0) + vec2(u_time * 0.5, u_time * 0.16));
    c += 0.10 * step(0.86, glint) * step(px, 0.14);
    // ฟองคลื่นวิ่งเข้าฝั่ง
    float shore = (SEA - e) * 55.0;
    float wave = fract(shore * 0.55 + u_time * 0.16 + patchy * 0.7);
    if (shore < 1.5 && wave > 0.80 && grain > 0.12) c = mix(c, vec3(0.90,0.96,0.96), 0.75 - shore * 0.3);
    if (shore < 0.16) c = vec3(0.86,0.94,0.92);
    if (u_sky.w > 2.5) c *= vec3(0.72,1.10,1.06);
    else if (u_sky.w > 1.5) {
      // ทะเลลาวา: แผ่นเปลือกดำลอยบนหินหลอม
      vec2 flow = p * 0.62 + vec2(u_time * 0.035, u_time * 0.02) + bend * 0.8;
      float crust = abs(noise(flow) - 0.5) + abs(noise(flow * 2.3 + 9.0) - 0.5) * 0.5;
      float heat = 1.0 - smoothstep(0.02, 0.24, crust);
      heat = max(heat, 1.0 - smoothstep(0.0, 1.3, shore)) * (0.86 + 0.14 * sin(u_time * 1.4 + patchy * 9.0));
      c = mix(vec3(0.17,0.075,0.075), vec3(0.72,0.17,0.06), smoothstep(0.0, 0.5, heat));
      c = mix(c, vec3(1.0,0.62,0.18), smoothstep(0.45, 0.9, heat));
      c = mix(c, vec3(1.0,0.90,0.52), smoothstep(0.92, 1.0, heat));
    } else if (u_sky.w > 0.5) {
      c = mix(c, vec3(0.42,0.62,0.74), 0.30);
      // แพน้ำแข็งลอย
      float floe = noise(p * 0.55 + vec2(u_time * 0.02, 0.0)) * 0.75 + noise(p * 1.9 + 31.0) * 0.25;
      float edge = 0.60 + 0.10 * step(0.42, deep);
      if (floe > edge) c = mix(vec3(0.86,0.93,0.97), vec3(0.76,0.87,0.94), step(0.55, patchy));
      else if (floe > edge - 0.018) c = vec3(0.60,0.77,0.86);
    }
    if (u_sky.x > 0.0 && u_sky.w < 1.5) {
      float ice = (1.0 - smoothstep(0.0, 7.0, shore)) * u_sky.x;
      if (noise(p * 1.7 + 5.0) < ice * 0.9) c = mix(c, vec3(0.84,0.92,0.97), 0.8);
    }
  } else {
    uint biome = land.r & 15u;
    uint use = land.r >> 4;
    if (biome < 2u) biome = 2u;
    c = ground(biome, grain, patchy);
    float boost = (float(land.g) - 128.0) / 100.0;
    // ป่ามองไกลเป็นพุ่มเข้ม
    float wood = float(land.b) / 255.0;
    float canopy = smoothstep(0.05, 0.14, px) * step(noise(p * 2.6), wood * 0.9);
    c = mix(c, c * vec3(0.62,0.74,0.62), canopy);
    bool icy = u_sky.w > 0.5 && u_sky.w < 1.5;
    if (e < SEA + 0.011 && biome != 9u && biome != 7u) c = icy ? mix(vec3(0.78,0.86,0.91), vec3(0.70,0.80,0.87), step(0.5, grain)) : mix(vec3(0.910,0.843,0.639), vec3(0.867,0.784,0.561), step(0.5, grain));

    ivec2 cell = ivec2(floor(p));
    uvec4 here = texelFetch(u_land, inside(cell), 0);
    if (((here.r >> 4) & 1u) == 1u && hash(cell + 5) > 0.3 && px < 0.2) {
      vec2 f = fract(p);
      float kind = hash(cell);
      bool across = kind > 0.5;
      float row = floor((across ? f.x : f.y) * 8.0);
      vec3 crop = kind < 0.35 ? vec3(0.871,0.753,0.369) : kind < 0.7 ? vec3(0.557,0.710,0.310) : vec3(0.706,0.569,0.369);
      vec3 plot = mod(row, 2.0) < 1.0 ? crop : crop * 0.83;
      vec2 edge = abs(f - 0.5);
      if (max(edge.x, edge.y) < 0.44) c = mix(c, plot, 0.9);
    }
    // พื้นเมือง: แผ่นหินสลับแนวถนน
    if (((texelFetch(u_land, tile, 0).r >> 4) & 4u) == 4u) {
      vec2 g = fract(p * 1.02 + 0.31);
      vec3 stone = mix(vec3(0.659,0.643,0.612), vec3(0.616,0.600,0.576), step(0.5, grain));
      if (min(g.x, g.y) < 0.17) stone = vec3(0.494,0.486,0.482);
      c = mix(c, stone, 0.93);
    }
    c = boost < 0.0
      ? mix(c, mix(vec3(0.753,0.651,0.427), vec3(0.231,0.188,0.180), smoothstep(0.75, 1.0, -boost)), min(-boost * 1.05, 0.92))
      : mix(c, vec3(0.361,0.659,0.263), boost * 0.42);

    // ดาวลาวาเป็นดินเถ้าภูเขาไฟ
    if (u_sky.w > 1.5 && u_sky.w < 2.5) {
      c = mix(c, dot(c, vec3(0.34,0.48,0.18)) * vec3(1.02,0.86,0.80), 0.55);
      float vein = abs(noise(p * 0.8 + 60.0) - 0.5);
      if (vein < 0.012 && biome != 9u) c = mix(c, vec3(1.0,0.45,0.14), 0.75);
    }
    // ดาวน้ำแข็งมีหิมะคลุมถาวรนอกโอเอซิส
    float frost = icy ? (biome > 6u ? 0.86 : 0.24) : 0.0;
    frost = max(frost, u_sky.x);
    if (frost > 0.0) {
      float fall = noise(p * 0.7 + 21.0) * 0.6 + noise(p * 3.1) * 0.4;
      float cover = smoothstep(0.0, 0.22, frost * 1.15 - fall);
      c = mix(c, mix(vec3(0.90,0.93,0.96), vec3(0.82,0.87,0.93), step(0.6, grain)), cover * 0.84);
    }
    if (u_sky.y > 0.0 && biome != 9u && biome != 4u && biome != 11u) {
      c = mix(c, c * vec3(1.05,1.06,0.94), u_sky.y);
      float bed = noise(p * 0.9 + 77.0);
      float flower = hash(ivec2(floor(p * 8.0)) + 3);
      vec3 petal = hash(ivec2(floor(p * 0.7))) > 0.5 ? vec3(1.0,0.66,0.80) : vec3(1.0,0.88,0.42);
      if (flower > 1.0 - 0.26 * u_sky.y * smoothstep(0.42, 0.7, bed)) c = mix(c, petal, 0.9 * (1.0 - smoothstep(0.1, 0.3, px)));
      c = mix(c, petal, 0.24 * u_sky.y * smoothstep(0.55, 0.75, bed) * smoothstep(0.06, 0.2, px));
    }
    // โลกร้อน: หญ้าเหลืองกรอบ
    if (u_sky.z > 0.0 && u_sky.w < 0.5) c = mix(c, c * vec3(1.12,0.98,0.74), min(u_sky.z * 1.1, 0.8));

    float light = height(q - 0.7) - height(q + 0.7);
    light = floor(light * 34.0 + 0.5) / 34.0;
    c *= 1.0 - clamp(light * 3.4, -0.26, 0.26);

    ivec2 near = ivec2(floor(p));
    float river = 9.0, road = 9.0;
    bool paved = ((here.r >> 5) & 1u) == 1u;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
      ivec2 t = inside(near + ivec2(x, y));
      uvec4 v = texelFetch(u_land, t, 0);
      if (v.a != 255u) {
        ivec2 n = t + ivec2(DIR[v.a & 7u]);
        river = min(river, segment(p + bend * 0.35, heart(t), heart(n)));
      }
      // ทแยงเฉพาะเมื่อไม่มีทางตรงเชื่อมอยู่แล้ว ถนนจึงไม่พันกันเป็นร่างแห
      bool shortcut = x != 0 && y != 0 && ((((texelFetch(u_land, inside(near + ivec2(x, 0)), 0).r | texelFetch(u_land, inside(near + ivec2(0, y)), 0).r) >> 5) & 1u) == 1u);
      if (paved && !shortcut && (x != 0 || y != 0) && ((v.r >> 5) & 1u) == 1u) road = min(road, segment(p + bend * 0.2, heart(near), heart(t)));
    }
    float wide = max(0.17, px * 0.75);
    if (river < wide) c = mix(vec3(0.255,0.518,0.710), vec3(0.439,0.690,0.804), step(0.72, noise(p * 6.0 - u_time * 0.8)));
    else if (river < wide + 0.09) c = mix(c, vec3(0.322,0.435,0.271), 0.55);
    if (road < 0.10) c = river < wide ? vec3(0.545,0.392,0.271) : mix(vec3(0.800,0.706,0.537), vec3(0.718,0.620,0.463), step(0.5, grain));

    // เขตแดน: เส้นประสีอาณาจักรบนขอบเข้ม จึงไม่ปนกับแม่น้ำ
    if (u_borders > 0.0) {
      vec2 b = p + (vec2(noise(p * 0.8 + 3.0), noise(p * 0.8 + 50.0)) - 0.5) * 1.1;
      vec4 mine = texelFetch(u_owner, inside(ivec2(floor(b))), 0);
      if (mine.a > 0.0) {
        float w = max(0.10, px * 1.4);
        bool line = false, inner = false;
        for (int i = 0; i < 8; i++) {
          vec2 d = DIR[i] * ((i & 1) == 1 ? 0.71 : 1.0);
          line = line || texelFetch(u_owner, inside(ivec2(floor(b + d * w))), 0).a != mine.a;
          inner = inner || texelFetch(u_owner, inside(ivec2(floor(b + d * (w * 2.0 + 0.35)))), 0).a != mine.a;
        }
        float dash = step(0.3, fract((p.x + p.y) * min(0.9, 0.12 / px)));
        if (line) c = mix(c * 0.72, mine.rgb, 0.25 + dash * 0.7);
        else c = mix(c, mine.rgb, inner ? 0.30 : smoothstep(0.03, 0.12, px) * 0.36);
      }
    }
  }

  // เงาเมฆลอยช้าๆ
  float cloud = noise(p * 0.045 + vec2(u_time * 0.012, u_time * 0.005)) * 0.7 + noise(p * 0.13 + u_time * 0.02) * 0.3;
  c *= 1.0 - 0.13 * smoothstep(0.58, 0.66, cloud);

  // ควันอุตสาหกรรมคลุมฟ้า
  c = mix(c, vec3(0.62,0.52,0.40), u_sky.z * 0.14 * smoothstep(0.3, 0.7, noise(p * 0.03 + vec2(u_time * 0.01, 0.0))));

  if (u_brush.w > 0.0) {
    float d = abs(length(raw - u_brush.xy) - u_brush.z);
    float dash = step(0.35, fract(atan(raw.y - u_brush.y, raw.x - u_brush.x) * 4.0 + u_time * 0.4));
    vec3 ring = u_brush.w > 1.5 ? vec3(0.93,0.36,0.28) : vec3(1.0,0.93,0.62);
    if (length(raw - u_brush.xy) < u_brush.z) c = mix(c, ring, 0.10);
    if (d < px * 1.6 && dash > 0.5) c = ring;
  }
  vec2 out_of = max(max(-raw, raw - vec2(SIZE)), 0.0);
  c = mix(c, vec3(0.055,0.063,0.071), step(0.001, out_of.x + out_of.y));
  color = vec4(c, 1.0);
}"#;

pub struct Terrain {
    program: glow::Program,
    vao: glow::VertexArray,
    textures: [glow::Texture; 3],
    uniforms: [Option<glow::UniformLocation>; 5],
    seen: Option<u32>,
}

impl Terrain {
    pub fn new(gl: &Gl) -> Result<Terrain, String> {
        let program = gl::program(gl, VERTEX, FRAGMENT)?;
        let textures = [gl::texture(gl)?, gl::texture(gl)?, gl::texture(gl)?];
        unsafe {
            gl.use_program(Some(program));
            for (i, name) in ["u_height", "u_land", "u_owner"].iter().enumerate() {
                gl.uniform_1_i32(gl.get_uniform_location(program, name).as_ref(), i as i32);
            }
            let uniforms =
                ["u_cam", "u_time", "u_brush", "u_borders", "u_sky"].map(|n| gl.get_uniform_location(program, n));
            Ok(Terrain { program, vao: gl.create_vertex_array()?, textures, uniforms, seen: None })
        }
    }

    pub fn forget(&mut self) {
        self.seen = None;
    }

    /// ส่งแผนที่ให้การ์ดจอเมื่อมีอะไรเปลี่ยน
    pub fn sync(&mut self, gl: &Gl, world: &World) {
        let map = &world.map;
        if self.seen == Some(map.version) {
            return;
        }
        self.seen = Some(map.version);
        let mut land = Vec::with_capacity(W * H * 4);
        let mut owner = Vec::with_capacity(W * H * 4);
        for i in 0..W * H {
            land.extend([
                map.biome[i] as u8 | map.land_use[i] << 4,
                (map.boost[i] as i16 + 128) as u8,
                map.wood[i],
                map.flow[i],
            ]);
            match map.owner[i].checked_sub(1) {
                Some(o) => {
                    let c = world.nations[o as usize].color;
                    owner.extend([c[0], c[1], c[2], (o % 255) as u8 + 1]);
                }
                None => owner.extend([0; 4]),
            }
        }
        let upload = |slot: usize, inner: u32, format: u32, kind: u32, data: &[u8]| unsafe {
            gl.active_texture(glow::TEXTURE0 + slot as u32);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.textures[slot]));
            let data = glow::PixelUnpackData::Slice(Some(data));
            gl.tex_image_2d(glow::TEXTURE_2D, 0, inner as i32, W as i32, H as i32, 0, format, kind, data);
        };
        upload(0, glow::R32F, glow::RED, glow::FLOAT, bytes(&map.elev));
        upload(1, glow::RGBA8UI, glow::RGBA_INTEGER, glow::UNSIGNED_BYTE, &land);
        upload(2, glow::RGBA8, glow::RGBA, glow::UNSIGNED_BYTE, &owner);
    }

    pub fn draw(&self, gl: &Gl, cam: &Camera, time: f32, brush: [f32; 4], borders: bool, sky: [f32; 4]) {
        unsafe {
            gl.use_program(Some(self.program));
            for (i, t) in self.textures.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*t));
            }
            let (x, y) = cam.to_world(0.0, 0.0);
            let [u_cam, u_time, u_brush, u_borders, u_sky] = &self.uniforms;
            gl.uniform_4_f32(u_cam.as_ref(), x, y, 1.0 / cam.zoom, cam.height);
            gl.uniform_1_f32(u_time.as_ref(), time);
            gl.uniform_4_f32(u_brush.as_ref(), brush[0], brush[1], brush[2], brush[3]);
            gl.uniform_1_f32(u_borders.as_ref(), borders as u8 as f32);
            gl.uniform_4_f32(u_sky.as_ref(), sky[0], sky[1], sky[2], sky[3]);
            gl.bind_vertex_array(Some(self.vao));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
        }
    }
}

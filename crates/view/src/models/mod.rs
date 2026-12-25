//! คลังโมเดลทั้งหมด หมายเลขในคลังคือที่อยู่ใน `Kit::meshes`

pub mod folk;
mod halls;
mod homes;
mod nature;
mod things;

use crate::mesh::{Mesh, Rgb};

/// แสงแวดล้อมที่แต่ละจุดได้รับ อบไว้ล่วงหน้าด้วย examples/bake
static AO: &[u8] = include_bytes!("ao.bin");
use folk::{Dress, Gear};

/// แต่ละชนิดของต้นไม้มีกี่แบบ
pub type Id = u16;

pub struct Kit {
    pub meshes: Vec<Mesh>,
    pub names: Vec<String>,
    pub oak: [Id; 4],
    pub birch: Id,
    pub pine: [Id; 4],
    pub jungle: [Id; 2],
    pub palm: [Id; 2],
    pub acacia: [Id; 2],
    pub cactus: [Id; 2],
    pub bush: [Id; 3],
    pub flowers: [Id; 3],
    pub rocks: [Id; 3],
    pub red_rocks: Id,
    pub pillars: Id,
    pub ore: [Id; 6],
    /// ดาวน้ำแข็ง: สนสีฟ้า ลูกกลมชมพู หนาม
    pub alien: [Id; 6],
    pub ember: [Id; 2],
    /// โมเดลย่อสำหรับมองจากไกล: พุ่มกลม ทรงกรวย บ้าน ตึก
    pub far: [Id; 4],
    pub tuft: Id,
    pub hut: [Id; 4],
    /// [วัฒนธรรม][ยุค 1..5][แบบ]
    pub house: [[[Id; 2]; 5]; 6],
    pub town: [Id; 5],
    pub future: [Id; 5],
    pub hall: [[Id; 8]; 6],
    pub temple: [Id; 3],
    pub windmill: Id,
    pub turbine: Id,
    pub factory: [Id; 2],
    pub gantry: Id,
    pub rocket: Id,
    pub statue: [Id; 2],
    pub campfire: Id,
    pub banner: Id,
    pub tower: Id,
    pub well: Id,
    pub stall: [Id; 2],
    pub hay: Id,
    pub fence: Id,
    pub rack: Id,
    pub lamp: [Id; 2],
    pub bench: Id,
    pub fountain: Id,
    pub yard: Id,
    pub balloon: Id,
    pub car: [Id; 3],
    pub wagon: [Id; 4],
    pub boat: [Id; 3],
    pub tank: Id,
    pub flag: Id,
    pub snowman: Id,
    pub meteor: Id,
    /// ชาวเมืองตามช่วงยุค [ช่วง][ผมสั้น ผมยาว ถือเครื่องมือ]
    pub folk: [[Id; 3]; 5],
    pub soldier: [Id; 5],
    pub child: Id,
    pub wolf: Id,
    pub deer: Id,
    pub sheep: Id,
    pub bird: Id,
    pub whale: Id,
    pub dragon: Id,
    pub tentacle: Id,
    pub saucer: Id,
    pub hand: Id,
}

impl Kit {
    /// ปั้นทุกชิ้นแล้วใส่เงาซอกมุมที่อบไว้
    pub fn load() -> Kit {
        let mut kit = Kit::carve();
        if let Some((_, shade)) = kit.open(AO) {
            let spots = kit.meshes.iter_mut().flat_map(|m| &mut m.verts);
            spots.zip(shade).for_each(|(v, ao)| v.misc[1] = *ao);
        }
        kit
    }

    /// หัวไฟล์ของเงาที่อบไว้: จำนวนจุดและผลรวมตำแหน่งของแต่ละชิ้น
    pub fn header(&self) -> Vec<u8> {
        let part = |m: &Mesh| {
            let sum: f64 = m.verts.iter().flat_map(|v| v.pos).map(|p| p.abs() as f64).sum();
            [(m.verts.len() as u32).to_le_bytes(), (sum as f32).to_le_bytes()].concat()
        };
        self.meshes.iter().flat_map(part).collect()
    }

    /// แยกหัวไฟล์กับเงา None ถ้าจำนวนจุดไม่ตรงกับโมเดล
    fn open<'a>(&self, ao: &'a [u8]) -> Option<(&'a [u8], &'a [u8])> {
        let (head, shade) = ao.split_at_checked(self.meshes.len() * 8)?;
        let same = head.chunks(8).zip(&self.meshes).all(|(h, m)| h[..4] == (m.verts.len() as u32).to_le_bytes());
        (same && shade.len() == self.meshes.iter().map(|m| m.verts.len()).sum::<usize>()).then_some((head, shade))
    }

    /// เงาตรงกับรูปทรงปัจจุบันหรือไม่ ยอมให้คลาดเคลื่อนเล็กน้อย เพราะแต่ละระบบปัดเศษไม่เท่ากัน
    pub fn baked_is_fresh(&self) -> bool {
        let sum = |h: &[u8]| f32::from_le_bytes([h[4], h[5], h[6], h[7]]);
        self.open(AO).is_some_and(|(head, _)| {
            head.chunks(8)
                .zip(self.header().chunks(8))
                .all(|(a, b)| (sum(a) - sum(b)).abs() <= sum(b).abs() * 1e-4 + 1e-3)
        })
    }

    pub fn carve() -> Kit {
        let (mut meshes, mut names) = (vec![], vec![]);
        let mut put = |name: String, m: Mesh| {
            meshes.push(m);
            names.push(name);
            (meshes.len() - 1) as Id
        };
        macro_rules! put {
            ($m:expr) => {
                put(stringify!($m).to_string(), $m)
            };
            ($tag:expr, $m:expr) => {
                put($tag, $m)
            };
        }
        const GREENS: [Rgb; 4] = [[104, 168, 52], [82, 148, 50], [128, 182, 58], [92, 156, 66]];
        const PINES: [Rgb; 4] = [[56, 138, 78], [72, 156, 74], [44, 122, 84], [96, 168, 70]];
        let pairs: [[Rgb; 2]; 3] =
            [[[246, 104, 140], [255, 240, 244]], [[255, 200, 70], [255, 250, 230]], [[166, 116, 232], [250, 150, 90]]];
        Kit {
            oak: [0, 1, 2, 3].map(|k| put!(nature::oak(k + 1, GREENS[k as usize]))),
            birch: put!(nature::birch(9)),
            pine: [0, 1, 2, 3].map(|k| put!(nature::pine(k + 11, PINES[k as usize], 3.9 + k as f32 * 0.35))),
            jungle: [0, 1].map(|k| put!(nature::jungle(k + 21, [[60, 150, 56], [86, 164, 50]][k as usize]))),
            palm: [0, 1].map(|k| put!(nature::palm(k + 25))),
            acacia: [0, 1].map(|k| put!(nature::acacia(k + 28))),
            cactus: [0, 1].map(|k| put!(nature::cactus(k))),
            bush: [0, 1, 2].map(|k| {
                let c: Rgb = [[104, 164, 56], [128, 168, 62], [84, 148, 60]][k as usize];
                put!(nature::bush(k + 31, c, [None, Some([250, 220, 90]), Some([246, 110, 150])][k as usize]))
            }),
            flowers: [0, 1, 2].map(|k| put!(nature::flowers(k + 35, pairs[k as usize]))),
            rocks: [0, 1, 2].map(|k| {
                put!(nature::rocks(k + 41, [[176, 170, 160], [160, 156, 152], [188, 180, 164]][k as usize], 1.0))
            }),
            red_rocks: put!(nature::rocks(45, [222, 142, 78], 1.3)),
            pillars: put!(nature::pillars(46, [230, 142, 70])),
            ore: [0, 1, 2, 3, 4, 5].map(|k| put!(nature::ore(k))),
            alien: [
                put!(nature::pine(51, [40, 160, 140], 4.4)),
                put!(nature::pine(52, [96, 140, 214], 4.0)),
                put!(nature::lolli(53, [240, 92, 124], [255, 220, 226])),
                put!(nature::lolli(54, [250, 150, 60], [120, 50, 40])),
                put!(nature::spikes(55, [70, 150, 120], [230, 130, 40])),
                put!(nature::pine(56, [226, 132, 52], 3.8)),
            ],
            ember: [0, 1].map(|k| put!(nature::ember(k + 58))),
            far: [
                put!(nature::far_round()),
                put!(nature::far_cone()),
                put!(homes::far_house(0.4)),
                put!(homes::far_house(4.0)),
            ],
            tuft: put!(nature::tuft()),
            hut: [0, 1, 2, 3].map(|k| put!(homes::hut(k))),
            house: [0, 1, 2, 3, 4, 5].map(|s| {
                [1, 2, 3, 4, 5].map(|a| [0, 1].map(|k| put!(format!("house s{s} a{a} k{k}"), homes::house(s, a, k))))
            }),
            town: [0, 1, 2, 3, 4].map(|k| put!(homes::town_house(k))),
            future: [0, 1, 2, 3, 4].map(|k| put!(homes::future(k))),
            hall: {
                let shared = [0, 6, 7].map(|a| put!(format!("hall a{a}"), halls::hall(0, a)));
                [0, 1, 2, 3, 4, 5].map(|s| {
                    [0, 1, 2, 3, 4, 5, 6, 7].map(|a| match a {
                        0 => shared[0],
                        6 => shared[1],
                        7 => shared[2],
                        _ => put!(format!("hall s{s} a{a}"), halls::hall(s, a)),
                    })
                })
            },
            temple: [0, 1, 2].map(|k| put!(halls::temple(k))),
            windmill: put!(halls::windmill()),
            turbine: put!(halls::turbine()),
            factory: [0, 1].map(|k| put!(halls::factory(k))),
            gantry: put!(halls::gantry()),
            rocket: put!(halls::rocket()),
            statue: [0, 1].map(|k| put!(halls::statue(k))),
            campfire: put!(things::campfire()),
            banner: put!(things::banner()),
            tower: put!(things::watchtower()),
            well: put!(things::well()),
            stall: [0, 1].map(|k| put!(things::stall(k))),
            hay: put!(things::haystack()),
            fence: put!(things::fence()),
            rack: put!(things::rack()),
            lamp: [false, true].map(|n| put!(things::lamp(n))),
            bench: put!(things::bench()),
            fountain: put!(things::fountain()),
            yard: put!(things::yard()),
            balloon: put!(things::balloon()),
            car: [0, 1, 2].map(|k| put!(things::hover_car(k))),
            wagon: [0, 1, 2, 3].map(|k| put!(things::wagon(k))),
            boat: [0, 1, 2].map(|k| put!(things::boat(k))),
            tank: put!(things::tank()),
            flag: put!(things::flag()),
            snowman: put!(things::snowman()),
            meteor: put!(things::meteor()),
            folk: [Dress::Fur, Dress::Tunic, Dress::Robe, Dress::Coat, Dress::Suit].map(|d| {
                [(false, Gear::None), (true, Gear::None), (false, Gear::Hoe)]
                    .map(|(long, gear)| put!(format!("folk {d:?} {long} {gear:?}"), folk::human(d, long, gear, 1.0)))
            }),
            soldier: [
                (Dress::Fur, Gear::Club),
                (Dress::Tunic, Gear::Spear),
                (Dress::Robe, Gear::Sword),
                (Dress::Coat, Gear::Rifle),
                (Dress::Suit, Gear::Blaster),
            ]
            .map(|(d, g)| put!(format!("soldier {g:?}"), folk::human(d, false, g, 1.0))),
            child: put!(folk::human(Dress::Tunic, true, Gear::None, 0.74)),
            wolf: put!(folk::wolf()),
            deer: put!(folk::deer()),
            sheep: put!(folk::sheep()),
            bird: put!(folk::bird()),
            whale: put!(folk::whale()),
            dragon: put!(folk::dragon()),
            tentacle: put!(folk::tentacle()),
            saucer: put!(folk::saucer()),
            hand: put!(folk::hand()),
            meshes,
            names,
        }
    }
}

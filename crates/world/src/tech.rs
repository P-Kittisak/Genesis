//! ยุคและการค้นพบ

use crate::map::Res;

pub const AGES: [&str; 8] =
    ["ยุคหิน", "ยุคเกษตรกรรม", "ยุคสำริด", "ยุคเหล็ก", "ยุคกลาง", "ยุคฟื้นฟูวิทยาการ", "ยุคอุตสาหกรรม", "ยุคอวกาศ"];
pub const PER_AGE: usize = 3;

/// สภาพแวดล้อมที่ทำให้คิดสิ่งนี้ได้เร็ว
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Need {
    Nothing,
    Forest,
    Hills,
    River,
    Coast,
    Has(Res),
}

impl Need {
    pub fn bit(self) -> u16 {
        match self {
            Need::Nothing => 0,
            Need::Forest => 1,
            Need::Hills => 2,
            Need::River => 4,
            Need::Coast => 8,
            Need::Has(r) => 16 << (r as u16),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Need::Nothing => "",
            Need::Forest => "ป่า",
            Need::Hills => "เนินเขา",
            Need::River => "แม่น้ำ",
            Need::Coast => "ชายฝั่ง",
            Need::Has(r) => r.name(),
        }
    }
}

pub struct Discovery {
    pub name: &'static str,
    pub gist: &'static str,
    /// ตัวคูณจำนวนคนที่ผืนดินเลี้ยงได้
    pub food: f32,
    /// ตัวคูณกำลังรบ
    pub war: f32,
    pub need: Need,
}

const fn d(name: &'static str, gist: &'static str, food: f32, war: f32, need: Need) -> Discovery {
    Discovery { name, gist, food, war, need }
}

/// ทุก 3 อย่างติดกันคือสิ่งที่ต้องรู้ก่อนพ้นยุคนั้น
pub static DISCOVERIES: [Discovery; 24] = [
    d("ไฟ", "หุงอาหารและขับไล่ความหนาว", 1.2, 1.0, Need::Forest),
    d("เครื่องมือหิน", "ล่าและตัดได้ดีขึ้น", 1.2, 1.2, Need::Hills),
    d("การเพาะปลูก", "ลงหลักปักฐานริมน้ำ", 2.3, 1.0, Need::River),
    d("การเลี้ยงสัตว์", "มีเนื้อ นม และแรงงาน", 1.35, 1.1, Need::Has(Res::Horse)),
    d("เครื่องปั้นดินเผา", "เก็บเสบียงข้ามปี", 1.3, 1.0, Need::River),
    d("การถลุงสำริด", "อาวุธและเครื่องมือโลหะ", 1.15, 1.5, Need::Has(Res::Copper)),
    d("ล้อเกวียน", "ขนของได้ไกล", 1.3, 1.1, Need::Has(Res::Horse)),
    d("ตัวอักษร", "จดกฎหมายและบัญชี", 1.1, 1.0, Need::River),
    d("การถลุงเหล็ก", "ขวานและดาบที่แกร่งกว่า", 1.3, 1.6, Need::Has(Res::Iron)),
    d("เหรียญกษาปณ์", "ค้าขายสะดวกขึ้น", 1.15, 1.0, Need::Has(Res::Gold)),
    d("การเดินเรือ", "แล่นข้ามทะเลใกล้ฝั่ง", 1.15, 1.1, Need::Coast),
    d("สถาปัตยกรรมหิน", "กำแพง สะพาน และทางส่งน้ำ", 1.3, 1.3, Need::Hills),
    d("มหาวิทยาลัย", "สอนและสืบทอดความรู้", 1.3, 1.0, Need::Nothing),
    d("ดินปืน", "กำแพงเมืองไม่มั่นคงอีกต่อไป", 1.2, 1.8, Need::Hills),
    d("แท่นพิมพ์", "ความรู้แพร่ถึงคนทั่วไป", 1.45, 1.0, Need::Forest),
    d("วิธีวิทยาศาสตร์", "ทดลอง วัด และพิสูจน์", 1.7, 1.1, Need::Nothing),
    d("เรือข้ามสมุทร", "ไปถึงทุกฝั่งของโลก", 1.6, 1.2, Need::Coast),
    d("เครื่องจักรไอน้ำ", "โรงงานเริ่มเดินเครื่อง", 3.0, 1.5, Need::Has(Res::Coal)),
    d("ไฟฟ้า", "เมืองสว่างไสวยามค่ำ", 2.0, 1.2, Need::River),
    d("การแพทย์สมัยใหม่", "โรคระบาดไม่น่ากลัวเท่าเดิม", 2.2, 1.0, Need::Nothing),
    d("จรวด", "พ้นจากแรงดึงของโลก", 1.4, 2.0, Need::Has(Res::Oil)),
    d("คอมพิวเตอร์", "เครื่องจักรช่วยคิด", 1.3, 1.4, Need::Nothing),
    d("พลังงานฟิวชัน", "ดวงอาทิตย์ในขวดแก้ว", 1.5, 1.2, Need::Coast),
    d("ยานข้ามดวงดาว", "มนุษย์ออกเดินทางสู่ดาวอื่น", 1.1, 1.0, Need::Nothing),
];

pub const SAILING: usize = 10;
pub const MASONRY: usize = 11;
pub const OCEANS: usize = 16;
pub const MEDICINE: usize = 19;

/// งานคิดที่ต้องใช้ต่อหนึ่งการค้นพบในแต่ละยุค
pub const COST: [f32; 8] = [130.0, 180.0, 230.0, 270.0, 290.0, 300.0, 300.0, 420.0];

pub fn cost(discovery: usize) -> f32 {
    COST[discovery / PER_AGE]
}

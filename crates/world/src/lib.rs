//! แบบจำลองโลกของเกมปฐมกาล เดินทีละปีด้วย [`World::step`] และให้ผลซ้ำได้จากเลขตั้งต้นเดิม
//! ผู้เล่นแทรกแซงได้สามทาง คือใช้พลัง [`World::cast`] ตอบจดหมาย [`World::answer`] และหยิบวาง [`World::put_down`]

mod cards;
mod cast;
mod chronicle;
mod city;
mod diplo;
mod faith;
mod letters;
mod life;
pub mod map;
mod names;
mod nation;
pub mod path;
mod power;
pub mod rng;
mod save;
mod state;
pub mod tech;
mod units;

pub use chronicle::{Event, EventKind, people};
pub use faith::{Creed, Faith};
pub use letters::{Choice, Deed, FOLK, LETTERS, Letter, Reply, Task, Tone};
pub use life::*;
pub use power::{CastError, Power};
pub use save::LoadError;
pub use state::*;

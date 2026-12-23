//! แบบจำลองโลกของเกมปฐมกาล เดินทีละปีด้วย [`World::step`] และให้ผลซ้ำได้จากเลขตั้งต้นเดิม
//! ผู้เล่นแทรกแซงได้ทาง [`World::cast`] ทางเดียว

mod cast;
mod chronicle;
mod city;
mod diplo;
mod faith;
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
pub use power::{CastError, Power};
pub use save::LoadError;
pub use state::*;

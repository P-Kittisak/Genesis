//! ปฐมกาล: เกมพระเจ้าที่อารยธรรมมนุษย์เติบโตเอง

mod cards;
mod engine;
mod fx;
mod gl;
mod hand;
mod icons;
mod input;
mod intro;
mod labels;
mod scene;
mod sound;
mod stage;
mod store;
mod story;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(ui::App);
}

use std::sync::Arc;

use nih_plug::prelude::*;
use nih_plug_iced::WindowState;

pub struct Preamp {}

#[derive(Params)]
pub struct UIParams {
    #[persist = "window-state"]
    window_state: Arc<WindowState>,

    pub treble: FloatParam,
}

fn main() {
    println!("Hello, world!");
}

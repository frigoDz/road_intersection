use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

pub const WINDOW_SIZE: u32 = 800;
pub const CENTER: i32 = 400;
pub const ROAD_START: i32 = 350;
pub const ROAD_WIDTH: u32 = 100;
pub const LIGHTS: [(i32, i32, u32, u32); 4] = [
    (415, 455, 20, 6),
    (365, 339, 20, 6),
    (339, 415, 6, 20),
    (455, 365, 6, 20),
];

pub fn draw(canvas: &mut Canvas<Window>) {
    canvas.set_draw_color(Color::RGB(30, 120, 40));
    canvas.clear();
    canvas.set_draw_color(Color::RGB(60, 60, 60));
    let _ = canvas.fill_rect(Rect::new(ROAD_START, 0, ROAD_WIDTH, WINDOW_SIZE));
    let _ = canvas.fill_rect(Rect::new(0, ROAD_START, WINDOW_SIZE, ROAD_WIDTH));
}

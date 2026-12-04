use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

pub const SPEED: f32 = 2.0;
pub const LEN: f32 = 30.0;
pub const GAP: f32 = 20.0;
pub const CAPACITY: usize = 335 / (LEN as usize + GAP as usize);

const SPAWN: [(f32, f32, f32, f32); 4] = [
    (425.0, 785.0, 0.0, -1.0),
    (375.0, 15.0, 0.0, 1.0),
    (15.0, 425.0, 1.0, 0.0),
    (785.0, 375.0, -1.0, 0.0),
];

fn lane(dx: f32, dy: f32) -> f32 {
    if dx > 0.0 || dy < 0.0 {
        425.0
    } else {
        375.0
    }
}

pub struct Car {
    pub x: f32,
    pub y: f32,
    dx: f32,
    dy: f32,
    pub origin: usize,
    turn: i32,
    turned: bool,
    next: (f32, f32),
    target: f32,
}

impl Car {
    pub fn new(origin: usize, turn: i32) -> Car {
        let (x, y, dx, dy) = SPAWN[origin];
        let next = match turn {
            1 => (-dy, dx),
            -1 => (dy, -dx),
            _ => (dx, dy),
        };
        Car { x, y, dx, dy, origin, turn, turned: turn == 0, next, target: lane(next.0, next.1) }
    }

    fn pos(&self) -> f32 {
        self.x * self.dx + self.y * self.dy
    }

    fn front(&self) -> f32 {
        self.pos() + LEN / 2.0
    }

    fn stop_line(&self) -> f32 {
        if self.dx + self.dy > 0.0 {
            350.0
        } else {
            -450.0
        }
    }

    fn size(&self) -> (f32, f32) {
        if self.dx != 0.0 {
            (LEN, 20.0)
        } else {
            (20.0, LEN)
        }
    }

    pub fn waiting(&self) -> bool {
        self.front() <= self.stop_line() + 0.01
    }

    pub fn in_box(&self) -> bool {
        let (w, h) = self.size();
        self.x - w / 2.0 < 450.0 && self.x + w / 2.0 > 350.0 && self.y - h / 2.0 < 450.0 && self.y + h / 2.0 > 350.0
    }

    pub fn gone(&self) -> bool {
        self.x < -30.0 || self.x > 830.0 || self.y < -30.0 || self.y > 830.0
    }

    pub fn blocked(&self, cars: &[Car], green: Option<usize>) -> bool {
        let gap = self.stop_line() - self.front();
        if green != Some(self.origin) && gap >= 0.0 && gap < SPEED {
            return true;
        }
        let side = if self.dx != 0.0 { self.y } else { self.x };
        cars.iter().any(|o| {
            let o_side = if o.dx != 0.0 { o.y } else { o.x };
            let d = o.pos() - self.pos();
            o.dx == self.dx && o.dy == self.dy && (o_side - side).abs() < 1.0 && d > 0.0 && d < LEN + GAP
        })
    }

    pub fn step(&mut self) {
        self.x += self.dx * SPEED;
        self.y += self.dy * SPEED;
        if !self.turned {
            let (p, d) = if self.dx != 0.0 { (self.x, self.dx) } else { (self.y, self.dy) };
            if (p - self.target) * d >= 0.0 {
                if self.dx != 0.0 {
                    self.x = self.target;
                } else {
                    self.y = self.target;
                }
                self.dx = self.next.0;
                self.dy = self.next.1;
                self.turned = true;
            }
        }
    }

    pub fn draw(&self, canvas: &mut Canvas<Window>) {
        let (w, h) = self.size();
        canvas.set_draw_color(match self.turn {
            -1 => Color::RGB(0, 150, 255),
            1 => Color::RGB(255, 220, 0),
            _ => Color::RGB(255, 255, 255),
        });
        let _ = canvas.fill_rect(Rect::new((self.x - w / 2.0) as i32, (self.y - h / 2.0) as i32, w as u32, h as u32));
    }
}

use crate::collision;
use crate::road;
use crate::traffic_light::TrafficLights;
use crate::vehicle::{Car, GAP, LEN, CAPACITY};
use rand::Rng;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use std::time::Duration;

fn spawn(cars: &mut Vec<Car>, origin: usize) {
    if cars.iter().filter(|car| car.origin == origin && car.waiting()).count() >= CAPACITY {
        return;
    }
    let car = Car::new(origin, rand::thread_rng().gen_range(-1..=1));
    let free = cars.iter().all(|other| {
        other.origin != origin
            || ((other.x - car.x).powi(2) + (other.y - car.y).powi(2)).sqrt() >= LEN + GAP
    });
    if free {
        cars.push(car);
    }
}

pub fn run() {
    let sdl = sdl2::init().unwrap();
    let window = sdl.video().unwrap().window("road_intersection", road::WINDOW_SIZE, road::WINDOW_SIZE)
        .position_centered().build().unwrap();
    let mut canvas = window.into_canvas().build().unwrap();
    let mut pump = sdl.event_pump().unwrap();
    let mut cars: Vec<Car> = Vec::new();
    let mut lights = TrafficLights::default();

    loop {
        for event in pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown { keycode: Some(Keycode::Escape), .. } => return,
                Event::KeyDown { keycode: Some(key), repeat: false, .. } => match key {
                    Keycode::Up => spawn(&mut cars, 0),
                    Keycode::Down => spawn(&mut cars, 1),
                    Keycode::Right => spawn(&mut cars, 2),
                    Keycode::Left => spawn(&mut cars, 3),
                    Keycode::R => spawn(&mut cars, rand::thread_rng().gen_range(0..4)),
                    _ => {}
                },
                _ => {}
            }
        }

        lights.update(&cars);
        let green = lights.green();
        let blocked: Vec<bool> = cars.iter().map(|car| collision::blocked(car, &cars, green)).collect();
        for (car, is_blocked) in cars.iter_mut().zip(blocked) {
            if !is_blocked {
                car.step();
            }
        }
        cars.retain(|car| !car.gone());

        road::draw(&mut canvas);
        for (i, light) in road::LIGHTS.iter().enumerate() {
            canvas.set_draw_color(if green == Some(i) { Color::RGB(0, 255, 0) } else { Color::RGB(255, 0, 0) });
            let _ = canvas.fill_rect(Rect::new(light.0, light.1, light.2, light.3));
        }
        for car in &cars {
            car.draw(&mut canvas);
        }
        canvas.present();
        std::thread::sleep(Duration::from_millis(16));
    }
}

use crate::vehicle::{Car, CAPACITY};

pub struct TrafficLights {
    green: Option<usize>,
    last: usize,
    timer: u32,
}

impl Default for TrafficLights {
    fn default() -> Self {
        Self { green: None, last: 3, timer: 0 }
    }
}

impl TrafficLights {
    pub fn green(&self) -> Option<usize> {
        self.green
    }

    pub fn update(&mut self, cars: &[Car]) {
        let mut queue = [0usize; 4];
        for car in cars {
            if car.waiting() {
                queue[car.origin] += 1;
            }
        }

        self.timer += 1;
        match self.green {
            Some(green) => {
                let at_capacity = queue[green] >= CAPACITY;
                let should_end = queue[green] == 0 || (!at_capacity && self.timer >= 30);
                if self.timer >= 30 && (should_end || self.timer >= 300) {
                    self.last = green;
                    self.green = None;
                }
            }
            None if !cars.iter().any(Car::in_box) => {
                if let Some(origin) = next_green(&queue, self.last) {
                    self.green = Some(origin);
                    self.timer = 0;
                }
            }
            None => {}
        }
    }
}

fn next_green(queue: &[usize; 4], last: usize) -> Option<usize> {
    (1..=4)
        .map(|i| (last + i) % 4)
        .find(|&origin| queue[origin] > 0)
}

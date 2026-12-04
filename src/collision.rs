use crate::vehicle::{Car, GAP, LEN, SPEED};

pub fn blocked(car: &Car, cars: &[Car], green: Option<usize>) -> bool {
    let gap = car.stop_line() - car.front();
    if green != Some(car.origin) && gap >= 0.0 && gap < SPEED {
        return true;
    }

    let side = if car.dx != 0.0 { car.y } else { car.x };
    cars.iter().any(|other| {
        let other_side = if other.dx != 0.0 { other.y } else { other.x };
        let distance = other.pos() - car.pos();
        other.dx == car.dx
            && other.dy == car.dy
            && (other_side - side).abs() < 1.0
            && distance > 0.0
            && distance < LEN + GAP
    })
}

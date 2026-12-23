use std::f64::consts::{E, PI};
use super::Angle;

const NEAR_ZERO: f64 = 1e-12;

pub fn constant(name: &str) -> Option<f64> {
    match name {
        "pi" | "π" => Some(PI),
        "e" => Some(E),
        _ => None,
    }
}

pub fn apply(name: &str, value: f64, angle: Angle) -> Option<f64> {
    let turned = angle.to_radians(value);
    let result = match name {
        "sin" => clean(turned.sin()),
        "cos" => clean(turned.cos()),
        "tan" if turned.cos().abs() < NEAR_ZERO => return None,
        "tan" => clean(turned.tan()),
        "asin" => angle.from_radians(value.asin()),
        "acos" => angle.from_radians(value.acos()),
        "atan" => angle.from_radians(value.atan()),
        "sqrt" | "√" => value.sqrt(),
        "ln" => value.ln(),
        "log" => value.log10(),
        "abs" => value.abs(),
        _ => return None,
    };
    result.is_finite().then_some(result)
}

pub fn factorial(value: f64) -> Option<f64> {
    let is_whole = value.fract() == 0. && (0. ..=170.).contains(&value);
    is_whole.then(|| (1..=value as u32).map(f64::from).product())
}

fn clean(value: f64) -> f64 {
    if value.abs() < NEAR_ZERO { 0. } else { value }
}

impl Angle {
    fn to_radians(self, value: f64) -> f64 {
        match self {
            Self::Degrees => value.to_radians(),
            Self::Radians => value,
        }
    }

    fn from_radians(self, value: f64) -> f64 {
        match self {
            Self::Degrees => value.to_degrees(),
            Self::Radians => value,
        }
    }
}

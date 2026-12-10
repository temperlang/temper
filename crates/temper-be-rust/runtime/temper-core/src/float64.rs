use super::{Error, Result};
use std::sync::Arc;

pub fn cmp(x: f64, y: f64) -> i32 {
    match (x.is_nan(), y.is_nan()) {
        (false, false) => match (x == 0.0, y == 0.0) {
            (true, true) => (x.signum() - y.signum()) as i32,
            _ => x.partial_cmp(&y).unwrap() as i32,
        },
        (x, y) => (x as i32) - (y as i32),
    }
    .signum()
}

pub fn cmp_option(x: Option<f64>, y: Option<f64>) -> i32 {
    match (x, y) {
        (Some(x), Some(y)) => cmp(x, y),
        _ => x.partial_cmp(&y).unwrap() as i32,
    }
}

/// The binary64 bits of `x`, every NaN as `0x7FF8000000000000`, as
/// Temper's f64 writes give it.
pub fn to_bits(x: f64) -> i64 {
    if x.is_nan() {
        return 0x7FF8_0000_0000_0000;
    }
    x.to_bits() as i64
}

pub fn from_bits(bits: i64) -> f64 {
    f64::from_bits(bits as u64)
}

pub fn to_float32_bits(x: f64) -> i32 {
    if x.is_nan() {
        return 0x7FC0_0000;
    }
    (x as f32).to_bits() as i32
}

pub fn from_float32_bits(bits: i32) -> f64 {
    f32::from_bits(bits as u32) as f64
}

pub fn round_to_float32(x: f64) -> f64 {
    x as f32 as f64
}

pub fn div(x: f64, y: f64) -> Result<f64> {
    if y == 0.0 {
        return Err(Error::new());
    }
    Ok(x / y)
}

pub fn max(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    x.max(y)
}

pub fn min(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() {
        return f64::NAN;
    }
    x.min(y)
}

/// Equal by Temper's `==`, so NaN is near NaN, or finite and within the
/// margin by IEEE's `<=`, which a NaN margin never is.
pub fn near(x: f64, y: f64, rel_tol: Option<f64>, abs_tol: Option<f64>) -> bool {
    let rel_tol = rel_tol.unwrap_or(1e-9);
    let abs_tol = abs_tol.unwrap_or(0.0);
    let margin = max(max(x.abs(), y.abs()) * rel_tol, abs_tol);
    cmp(x, y) == 0 || x.is_finite() && y.is_finite() && (x - y).abs() <= margin
}

pub fn rem(x: f64, y: f64) -> Result<f64> {
    if y == 0.0 {
        return Err(Error::new());
    }
    Ok(x % y)
}

pub fn sign(x: f64) -> f64 {
    match () {
        _ if x == 0.0 => x,
        _ => x.signum(),
    }
}

pub fn to_int(x: f64) -> Result<i32> {
    match () {
        _ if x > (i32::MIN as f64) - 1.0 && x < (i32::MAX as f64) + 1.0 => Ok(x as i32),
        _ => Err(Error::new()),
    }
}

const MANTISSA_MAX: f64 = (1i64 << 53) as f64;

pub fn to_int64(x: f64) -> Result<i64> {
    match () {
        _ if x > -MANTISSA_MAX && x < MANTISSA_MAX => Ok(x as i64),
        _ => Err(Error::new()),
    }
}

pub fn to_string(x: f64) -> Arc<String> {
    match () {
        // No floats in patterns, but still can compare.
        _ if x == f64::INFINITY => "Infinity".to_string(),
        _ if x == f64::NEG_INFINITY => "-Infinity".to_string(),
        // "NaN" is default for NaN, but avoid later logic.
        _ if x.is_nan() => "NaN".to_string(),
        _ => match () {
            _ if x == 0.0 || (0.001..10_000_000.0).contains(&x.abs()) => {
                let mut text = x.to_string();
                if !text.contains('.') {
                    text.push_str(".0");
                }
                text
            }
            _ => {
                let mut text = format!("{x:e}");
                if x.abs() > 1.0 {
                    let index = text.find('e').unwrap();
                    let replacement = match () {
                        _ if text.contains('.') => "e+",
                        _ => ".0e+",
                    };
                    text.replace_range(index..index + 1, replacement);
                }
                text
            }
        },
    }
    .into()
}

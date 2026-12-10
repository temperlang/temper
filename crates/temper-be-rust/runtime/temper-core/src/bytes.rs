use super::{index_out_of_bounds, AsStr, Error, ListedTrait, Result};
use std::ops::Range;
use std::sync::{Arc, RwLock};

fn span_of(len: usize, offset: i32, size: usize) -> Option<Range<usize>> {
    let start = usize::try_from(offset).ok()?;
    (start <= len && size <= len - start).then(|| start..start + size)
}

fn out_of_span(len: usize, offset: i32) -> ! {
    match usize::try_from(offset) {
        Ok(start) => index_out_of_bounds(start.max(len) as i32, len),
        Err(_) => index_out_of_bounds(offset, len),
    }
}

fn span(len: usize, offset: i32, size: usize) -> Range<usize> {
    span_of(len, offset, size).unwrap_or_else(|| out_of_span(len, offset))
}

fn read<const N: usize>(bytes: &[u8], offset: i32) -> [u8; N] {
    bytes[span(bytes.len(), offset, N)].try_into().unwrap()
}

fn in_range(value: i64, low: i64, high: i64, width: &str) -> std::result::Result<i64, String> {
    match value < low || value > high {
        true => Err(format!("value {value} out of range for {width}")),
        false => Ok(value),
    }
}

fn checked(value: i64, low: i64, high: i64, width: &str) -> i64 {
    in_range(value, low, high, width).unwrap_or_else(|message| panic!("{message}"))
}

fn f32_bits(value: f64) -> u32 {
    super::float64::to_float32_bits(value) as u32
}

fn f64_bits(value: f64) -> u64 {
    super::float64::to_bits(value) as u64
}

fn append_array<const N: usize>(builder: &Arc<RwLock<Vec<u8>>>, bytes: [u8; N]) {
    builder.write().unwrap().extend_from_slice(&bytes);
}

/// Writes `value` at `offset`, or panics for a bad span, else a bad value,
/// once the write lock is released, since a panic holding it would poison
/// the builder for a host that catches the panic.
fn set_array<const N: usize>(
    builder: &Arc<RwLock<Vec<u8>>>,
    offset: i32,
    value: std::result::Result<[u8; N], String>,
) {
    let mut bytes = builder.write().unwrap();
    let len = bytes.len();
    match (span_of(len, offset, N), value) {
        (Some(range), Ok(value)) => bytes[range].copy_from_slice(&value),
        (None, _) => {
            drop(bytes);
            out_of_span(len, offset)
        }
        (Some(_), Err(message)) => {
            drop(bytes);
            panic!("{message}")
        }
    }
}

pub fn len(bytes: &[u8]) -> i32 {
    bytes.len() as i32
}

pub fn get(bytes: &[u8], index: i32) -> i32 {
    read::<1>(bytes, index)[0] as i32
}

pub fn get_i8(bytes: &[u8], offset: i32) -> i32 {
    i8::from_be_bytes(read(bytes, offset)) as i32
}

pub fn get_u16_be(bytes: &[u8], offset: i32) -> i32 {
    u16::from_be_bytes(read(bytes, offset)) as i32
}

pub fn get_u16_le(bytes: &[u8], offset: i32) -> i32 {
    u16::from_le_bytes(read(bytes, offset)) as i32
}

pub fn get_i16_be(bytes: &[u8], offset: i32) -> i32 {
    i16::from_be_bytes(read(bytes, offset)) as i32
}

pub fn get_i16_le(bytes: &[u8], offset: i32) -> i32 {
    i16::from_le_bytes(read(bytes, offset)) as i32
}

pub fn get_i32_be(bytes: &[u8], offset: i32) -> i32 {
    i32::from_be_bytes(read(bytes, offset))
}

pub fn get_i32_le(bytes: &[u8], offset: i32) -> i32 {
    i32::from_le_bytes(read(bytes, offset))
}

pub fn get_u32_be(bytes: &[u8], offset: i32) -> i64 {
    u32::from_be_bytes(read(bytes, offset)) as i64
}

pub fn get_u32_le(bytes: &[u8], offset: i32) -> i64 {
    u32::from_le_bytes(read(bytes, offset)) as i64
}

pub fn get_i64_be(bytes: &[u8], offset: i32) -> i64 {
    i64::from_be_bytes(read(bytes, offset))
}

pub fn get_i64_le(bytes: &[u8], offset: i32) -> i64 {
    i64::from_le_bytes(read(bytes, offset))
}

pub fn get_f32_be(bytes: &[u8], offset: i32) -> f64 {
    f32::from_be_bytes(read(bytes, offset)) as f64
}

pub fn get_f32_le(bytes: &[u8], offset: i32) -> f64 {
    f32::from_le_bytes(read(bytes, offset)) as f64
}

pub fn get_f64_be(bytes: &[u8], offset: i32) -> f64 {
    f64::from_be_bytes(read(bytes, offset))
}

pub fn get_f64_le(bytes: &[u8], offset: i32) -> f64 {
    f64::from_le_bytes(read(bytes, offset))
}

pub fn slice(bytes: &[u8], begin: i32, end: i32) -> Arc<[u8]> {
    let clamp = |i: i32| (i.max(0) as usize).min(bytes.len());
    let (begin, end) = (clamp(begin), clamp(end));
    Arc::from(&bytes[begin..end.max(begin)])
}

pub fn concat(parts: &dyn ListedTrait<Arc<[u8]>>) -> Arc<[u8]> {
    let parts = parts.to_list();
    let total = parts.iter().map(|part| part.len()).sum();
    let mut out: Arc<[u8]> = std::iter::repeat(0).take(total).collect();
    let slots = Arc::get_mut(&mut out).unwrap();
    let mut at = 0;
    for part in parts.iter() {
        slots[at..at + part.len()].copy_from_slice(part);
        at += part.len();
    }
    out
}

pub fn from_utf8(bytes: &[u8]) -> Result<Arc<String>> {
    match std::str::from_utf8(bytes) {
        Ok(text) => Ok(Arc::new(text.to_string())),
        Err(e) => Err(Error::with_source(Arc::new(e))),
    }
}

pub fn from_utf8_lossy(bytes: &[u8]) -> Arc<String> {
    Arc::new(String::from_utf8_lossy(bytes).into_owned())
}

pub fn from_valid_utf8(bytes: &[u8], begin: i32, end: i32) -> Arc<String> {
    let text = std::str::from_utf8(&bytes[begin as usize..end as usize]);
    Arc::new(text.expect("core's UTF-8 bodies pass only valid ranges").to_string())
}

pub fn to_utf8(text: impl AsStr) -> Arc<[u8]> {
    Arc::from(text.as_str().as_bytes())
}

pub mod builder {
    use super::{append_array, checked, f32_bits, f64_bits, in_range, set_array};
    use crate::AsStr;
    use std::sync::{Arc, RwLock};

    pub fn len(builder: &Arc<RwLock<Vec<u8>>>) -> i32 {
        builder.read().unwrap().len() as i32
    }

    pub fn append(builder: &Arc<RwLock<Vec<u8>>>, bytes: impl AsRef<[u8]>) {
        builder.write().unwrap().extend_from_slice(bytes.as_ref());
    }

    pub fn append_utf8(builder: &Arc<RwLock<Vec<u8>>>, text: impl AsStr) {
        append(builder, text.as_str().as_bytes());
    }

    pub fn to_bytes(builder: &Arc<RwLock<Vec<u8>>>) -> Arc<[u8]> {
        Arc::from(builder.read().unwrap().as_slice())
    }

    pub fn append_u8(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        append_array(builder, [checked(value as i64, 0, 0xFF, "u8") as u8]);
    }

    pub fn append_i8(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        append_array(builder, [checked(value as i64, -0x80, 0x7F, "i8") as u8]);
    }

    pub fn append_u16_be(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        let v = checked(value as i64, 0, 0xFFFF, "u16") as u16;
        append_array(builder, v.to_be_bytes());
    }

    pub fn append_u16_le(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        let v = checked(value as i64, 0, 0xFFFF, "u16") as u16;
        append_array(builder, v.to_le_bytes());
    }

    pub fn append_i16_be(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        let v = checked(value as i64, -0x8000, 0x7FFF, "i16") as i16;
        append_array(builder, v.to_be_bytes());
    }

    pub fn append_i16_le(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        let v = checked(value as i64, -0x8000, 0x7FFF, "i16") as i16;
        append_array(builder, v.to_le_bytes());
    }

    pub fn append_i32_be(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        append_array(builder, value.to_be_bytes());
    }

    pub fn append_i32_le(builder: &Arc<RwLock<Vec<u8>>>, value: i32) {
        append_array(builder, value.to_le_bytes());
    }

    pub fn append_u32_be(builder: &Arc<RwLock<Vec<u8>>>, value: i64) {
        let v = checked(value, 0, 0xFFFF_FFFF, "u32") as u32;
        append_array(builder, v.to_be_bytes());
    }

    pub fn append_u32_le(builder: &Arc<RwLock<Vec<u8>>>, value: i64) {
        let v = checked(value, 0, 0xFFFF_FFFF, "u32") as u32;
        append_array(builder, v.to_le_bytes());
    }

    pub fn append_i64_be(builder: &Arc<RwLock<Vec<u8>>>, value: i64) {
        append_array(builder, value.to_be_bytes());
    }

    pub fn append_i64_le(builder: &Arc<RwLock<Vec<u8>>>, value: i64) {
        append_array(builder, value.to_le_bytes());
    }

    pub fn append_f32_be(builder: &Arc<RwLock<Vec<u8>>>, value: f64) {
        append_array(builder, f32_bits(value).to_be_bytes());
    }

    pub fn append_f32_le(builder: &Arc<RwLock<Vec<u8>>>, value: f64) {
        append_array(builder, f32_bits(value).to_le_bytes());
    }

    pub fn append_f64_be(builder: &Arc<RwLock<Vec<u8>>>, value: f64) {
        append_array(builder, f64_bits(value).to_be_bytes());
    }

    pub fn append_f64_le(builder: &Arc<RwLock<Vec<u8>>>, value: f64) {
        append_array(builder, f64_bits(value).to_le_bytes());
    }

    pub fn set_u8(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, 0, 0xFF, "u8");
        set_array(builder, offset, v.map(|v| [v as u8]));
    }

    pub fn set_i8(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, -0x80, 0x7F, "i8");
        set_array(builder, offset, v.map(|v| [v as u8]));
    }

    pub fn set_u16_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, 0, 0xFFFF, "u16");
        set_array(builder, offset, v.map(|v| (v as u16).to_be_bytes()));
    }

    pub fn set_u16_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, 0, 0xFFFF, "u16");
        set_array(builder, offset, v.map(|v| (v as u16).to_le_bytes()));
    }

    pub fn set_i16_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, -0x8000, 0x7FFF, "i16");
        set_array(builder, offset, v.map(|v| (v as i16).to_be_bytes()));
    }

    pub fn set_i16_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        let v = in_range(value as i64, -0x8000, 0x7FFF, "i16");
        set_array(builder, offset, v.map(|v| (v as i16).to_le_bytes()));
    }

    pub fn set_i32_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        set_array(builder, offset, Ok(value.to_be_bytes()));
    }

    pub fn set_i32_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i32) {
        set_array(builder, offset, Ok(value.to_le_bytes()));
    }

    pub fn set_u32_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i64) {
        let v = in_range(value, 0, 0xFFFF_FFFF, "u32");
        set_array(builder, offset, v.map(|v| (v as u32).to_be_bytes()));
    }

    pub fn set_u32_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i64) {
        let v = in_range(value, 0, 0xFFFF_FFFF, "u32");
        set_array(builder, offset, v.map(|v| (v as u32).to_le_bytes()));
    }

    pub fn set_i64_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i64) {
        set_array(builder, offset, Ok(value.to_be_bytes()));
    }

    pub fn set_i64_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: i64) {
        set_array(builder, offset, Ok(value.to_le_bytes()));
    }

    pub fn set_f32_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: f64) {
        set_array(builder, offset, Ok(f32_bits(value).to_be_bytes()));
    }

    pub fn set_f32_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: f64) {
        set_array(builder, offset, Ok(f32_bits(value).to_le_bytes()));
    }

    pub fn set_f64_be(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: f64) {
        set_array(builder, offset, Ok(f64_bits(value).to_be_bytes()));
    }

    pub fn set_f64_le(builder: &Arc<RwLock<Vec<u8>>>, offset: i32, value: f64) {
        set_array(builder, offset, Ok(f64_bits(value).to_le_bytes()));
    }
}

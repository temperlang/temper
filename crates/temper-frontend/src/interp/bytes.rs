use super::{Abrupt, R, Val, out_of_bounds};
use crate::widths::{Holder, Order, WIDTHS, Width};
use std::cell::RefCell;
use std::rc::Rc;

/// The width and byte order an accessor's name, after `get`, `append` or
/// `set`, names: a byte order on every multi-byte width, none on others.
fn typed(name: &str) -> Option<(Width, Order)> {
    let (stem, order) = match (name.strip_suffix("Be"), name.strip_suffix("Le")) {
        (Some(stem), _) => (stem, Some(Order::Be)),
        (_, Some(stem)) => (stem, Some(Order::Le)),
        _ => (name, None),
    };
    let width = WIDTHS.into_iter().find(|w| w.stem() == stem)?;
    match (width.bytes(), order) {
        (1, None) => Some((width, Order::Be)),
        (1, Some(_)) | (_, None) => None,
        (_, Some(order)) => Some((width, order)),
    }
}

fn span(offset: i32, size: usize, len: usize) -> Result<std::ops::Range<usize>, Abrupt> {
    match usize::try_from(offset) {
        Ok(start) if start + size <= len => Ok(start..start + size),
        Ok(start) => Err(out_of_bounds(start.max(len) as i64, len)),
        Err(_) => Err(out_of_bounds(offset as i64, len)),
    }
}

fn read(bytes: &[u8], width: Width, order: Order) -> Val {
    let mut be = [0u8; 8];
    let size = bytes.len();
    be[8 - size..].copy_from_slice(bytes);
    if order == Order::Le {
        be[8 - size..].reverse();
    }
    let bits = u64::from_be_bytes(be);
    match width {
        Width::U8 | Width::U16 => Val::Int(bits as i32),
        Width::I8 => Val::Int(bits as u8 as i8 as i32),
        Width::I16 => Val::Int(bits as u16 as i16 as i32),
        Width::I32 => Val::Int(bits as u32 as i32),
        Width::U32 | Width::I64 | Width::U64 => Val::Int64(bits as i64),
        Width::F32 => Val::Float(f32::from_bits(bits as u32) as f64),
        Width::F64 => Val::Float(f64::from_bits(bits)),
    }
}

/// An integer's bits, if it's in the width's range; its low bytes are
/// what's written.
fn int_bits(width: Width, v: i64) -> Result<u64, Abrupt> {
    match width.range() {
        Some((lo, hi)) if v < lo || v > hi => {
            Err(Abrupt::Panic(width.out_of_range(&v.to_string())))
        }
        _ => Ok(v as u64),
    }
}

fn write(value: &Val, width: Width, order: Order) -> Result<Vec<u8>, Abrupt> {
    let bits: u64 = match (width.holder(), width, value) {
        (Holder::Int, _, Val::Int(v)) => int_bits(width, i64::from(*v))?,
        (Holder::Int64, _, Val::Int64(v)) => int_bits(width, *v)?,
        (_, Width::F32, Val::Float(v)) if v.is_nan() => 0x7FC0_0000,
        (_, Width::F32, Val::Float(v)) => (*v as f32).to_bits() as u64,
        (_, Width::F64, Val::Float(v)) if v.is_nan() => 0x7FF8_0000_0000_0000,
        (_, Width::F64, Val::Float(v)) => v.to_bits(),
        _ => return Err(super::fail(format!("Wrong value for {}", width.name()))),
    };
    let size = width.bytes() as usize;
    let mut bytes = bits.to_be_bytes()[8 - size..].to_vec();
    if order == Order::Le {
        bytes.reverse();
    }
    Ok(bytes)
}

pub(super) fn bytes_method(bytes: &Rc<[u8]>, name: &str, args: &[Val]) -> Option<R> {
    let len = bytes.len();
    Some(match (name, args) {
        ("get", [Val::Int(i)]) => span(*i, 1, len).map(|r| Val::Int(bytes[r.start] as i32)),
        ("slice", [Val::Int(begin), Val::Int(end)]) => {
            let clamp = |i: i32| (i.max(0) as usize).min(len);
            let (begin, end) = (clamp(*begin), clamp(*end));
            Ok(Val::Bytes(bytes[begin..end.max(begin)].into()))
        }
        ("eq", [Val::Bytes(other)]) => Ok(Val::Bool(bytes == other)),
        (name, [Val::Int(offset)]) => {
            let (width, order) = typed(name.strip_prefix("get")?)?;
            span(*offset, width.bytes() as usize, len).map(|r| read(&bytes[r], width, order))
        }
        _ => return None,
    })
}

pub(super) fn builder_method(
    builder: &Rc<RefCell<Vec<u8>>>,
    name: &str,
    args: &[Val],
) -> Option<R> {
    Some(match (name, args) {
        ("append", [Val::Bytes(bytes)]) => {
            builder.borrow_mut().extend_from_slice(bytes);
            Ok(Val::Void)
        }
        ("appendUtf8", [Val::Str(text)]) => {
            builder.borrow_mut().extend_from_slice(text.as_bytes());
            Ok(Val::Void)
        }
        ("toBytes", []) => Ok(Val::Bytes(builder.borrow().as_slice().into())),
        (name, [value]) => {
            let (width, order) = typed(name.strip_prefix("append")?)?;
            write(value, width, order).map(|bytes| {
                builder.borrow_mut().extend_from_slice(&bytes);
                Val::Void
            })
        }
        (name, [Val::Int(offset), value]) => {
            let (width, order) = typed(name.strip_prefix("set")?)?;
            let len = builder.borrow().len();
            span(*offset, width.bytes() as usize, len).and_then(|r| {
                let bytes = write(value, width, order)?;
                builder.borrow_mut()[r].copy_from_slice(&bytes);
                Ok(Val::Void)
            })
        }
        _ => return None,
    })
}

pub(super) fn concat(parts: &[Val]) -> R {
    let mut out = Vec::new();
    for part in parts {
        match part {
            Val::Bytes(bytes) => out.extend_from_slice(bytes),
            _ => return Err(super::fail("concat's parts aren't Bytes")),
        }
    }
    Ok(Val::Bytes(out.into()))
}

pub(super) fn from_utf8(bytes: &[u8], lossy: bool) -> R {
    match (std::str::from_utf8(bytes), lossy) {
        (Ok(text), _) => Ok(Val::Str(text.into())),
        (Err(_), false) => Err(Abrupt::Fail(None)),
        (Err(_), true) => Ok(Val::Str(String::from_utf8_lossy(bytes).into())),
    }
}

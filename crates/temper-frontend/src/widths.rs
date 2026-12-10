//! The fixed widths that `Bytes`' typed reads and `BytesBuilder`'s
//! appends take (RFC 663's B3) and layouts' field layouts name (RFC
//! 664's L2): each one's name, size, value type and range, for the
//! interpreter's accessors ([`crate::interp`]) and the code layouts
//! generate alike.

/// A byte order, as an accessor's name ends: `Be` or `Le`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Order {
    Be,
    Le,
}

impl Order {
    /// What a multi-byte accessor's name ends with.
    pub(crate) fn suffix(self) -> &'static str {
        match self {
            Order::Be => "Be",
            Order::Le => "Le",
        }
    }
}

/// The type a width's values are held in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    Int,
    Int64,
    Float64,
}

impl Holder {
    /// Its core type's name.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Holder::Int => "Int",
            Holder::Int64 => "Int64",
            Holder::Float64 => "Float64",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Width {
    U8,
    I8,
    U16,
    I16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

/// Every width, in the order RFC 663's B3 lists them.
pub(crate) const WIDTHS: [Width; 10] = [
    Width::U8,
    Width::I8,
    Width::U16,
    Width::I16,
    Width::I32,
    Width::U32,
    Width::I64,
    Width::U64,
    Width::F32,
    Width::F64,
];

impl Width {
    /// Its name, as a field layout's, `@u8`, and in range messages.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Width::U8 => "u8",
            Width::I8 => "i8",
            Width::U16 => "u16",
            Width::I16 => "i16",
            Width::I32 => "i32",
            Width::U32 => "u32",
            Width::I64 => "i64",
            Width::U64 => "u64",
            Width::F32 => "f32",
            Width::F64 => "f64",
        }
    }

    pub(crate) fn bytes(self) -> u32 {
        match self {
            Width::U8 | Width::I8 => 1,
            Width::U16 | Width::I16 => 2,
            Width::I32 | Width::U32 | Width::F32 => 4,
            Width::I64 | Width::U64 | Width::F64 => 8,
        }
    }

    /// What its accessors' names have after `get`, `append` or `set`, and
    /// before a byte order: `U8`, `U64Bits`.
    pub(crate) fn stem(self) -> &'static str {
        match self {
            Width::U8 => "U8",
            Width::I8 => "I8",
            Width::U16 => "U16",
            Width::I16 => "I16",
            Width::I32 => "I32",
            Width::U32 => "U32",
            Width::I64 => "I64",
            Width::U64 => "U64Bits",
            Width::F32 => "F32",
            Width::F64 => "F64",
        }
    }

    /// The byte order its accessors' names end with: none for one byte.
    pub(crate) fn order_suffix(self, order: Order) -> &'static str {
        match self.bytes() {
            1 => "",
            _ => order.suffix(),
        }
    }

    pub(crate) fn holder(self) -> Holder {
        match self {
            Width::U8 | Width::I8 | Width::U16 | Width::I16 | Width::I32 => Holder::Int,
            Width::U32 | Width::I64 | Width::U64 => Holder::Int64,
            Width::F32 | Width::F64 => Holder::Float64,
        }
    }

    /// The values it holds, least and greatest, where that's less than its
    /// holder's whole range.
    pub(crate) fn range(self) -> Option<(i64, i64)> {
        let unsigned = |bits: u32| (0, (1i64 << bits) - 1);
        let signed = |bits: u32| (-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1);
        match self {
            Width::U8 => Some(unsigned(8)),
            Width::I8 => Some(signed(8)),
            Width::U16 => Some(unsigned(16)),
            Width::I16 => Some(signed(16)),
            Width::U32 => Some(unsigned(32)),
            Width::I32 | Width::I64 | Width::U64 | Width::F32 | Width::F64 => None,
        }
    }

    /// Core's panic message for a value outside its range, the value as
    /// `value` writes it.
    pub(crate) fn out_of_range(self, value: &str) -> String {
        format!("value {value} out of range for {}", self.name())
    }
}

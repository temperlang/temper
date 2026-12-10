use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            INTS__BYTE_SIZE.set(22).unwrap_or_else(|_| panic!());
            let ints = Ints::new(255, -128, 65535, -2, -1, 258, 4294967295, 16909060);
            let int_bytes = ints.encode();
            println!("Ints {}: {}", Ints::byte_size(), hex(int_bytes.clone()));
            let ints_back = Ints::decode_exact(int_bytes.clone()).unwrap_or_else(|_| panic!());
            println!(
                "{} {} {} {} {} {} {} {}",
                ints_back.0.a,
                ints_back.0.b,
                ints_back.0.c,
                ints_back.0.d,
                ints_back.0.e,
                ints_back.0.f,
                ints_back.0.g,
                ints_back.0.h
            );
            WIDE__BYTE_SIZE.set(36).unwrap_or_else(|_| panic!());
            let two: f64 = 2.0;
            let largest = (two - two.powf(-23.0)) * two.powf(127.0);
            let int64_min = (-9223372036854775807i64).wrapping_sub(1);
            let wide = Wide::new(
                int64_min,
                -1,
                0.3333333333333333,
                1.5,
                Arc::new(vec![largest + two.powf(102.0), -0.0]),
            );
            let wide_bytes = wide.encode();
            println!("Wide {}: {}", Wide::byte_size(), hex(wide_bytes.clone()));
            let top = temper_core::ListedTrait::get(&wide.0.e, 0);
            println!(
                "{} {} {} {} {}",
                wide.0.a,
                wide.0.b,
                temper_core::float64::to_string(wide.0.c),
                temper_core::float64::cmp(wide.0.c, 0.3333333333333333) == 0,
                temper_core::float64::cmp(top, largest) == 0
            );
            let wide_back = Wide::decode_exact(wide_bytes.clone()).unwrap_or_else(|_| panic!());
            println!(
                "{} {} {} {} {} {}",
                wide_back.0.a == wide.0.a,
                wide_back.0.b,
                temper_core::float64::cmp(wide_back.0.c, wide.0.c) == 0,
                temper_core::float64::to_string(wide_back.0.d),
                temper_core::float64::cmp(
                    temper_core::ListedTrait::get(&wide_back.0.e, 0),
                    temper_core::ListedTrait::get(&wide.0.e, 0),
                ) == 0,
                temper_core::float64::to_string(temper_core::ListedTrait::get(&wide_back.0.e, 1))
            );
            let nans = Arc::new(std::sync::RwLock::new(Vec::new()));
            temper_core::bytes::builder::append_i64_le(&nans, 0);
            temper_core::bytes::builder::append_i64_le(&nans, 0);
            temper_core::bytes::builder::append_u32_le(&nans, 2143289345);
            temper_core::bytes::builder::append_i64_be(&nans, 9218868437227405313);
            temper_core::bytes::builder::append_u32_be(&nans, 2143289345);
            temper_core::bytes::builder::append_u32_be(&nans, 0);
            let nan_bytes = temper_core::bytes::builder::to_bytes(&nans);
            let nan_wide = Wide::decode_exact(nan_bytes.clone()).unwrap_or_else(|_| panic!());
            println!(
                "{} {} {}",
                temper_core::float64::to_string(nan_wide.0.c),
                temper_core::float64::to_string(nan_wide.0.d),
                temper_core::float64::to_string(temper_core::ListedTrait::get(&nan_wide.0.e, 0))
            );
            println!("{}", hex(nan_bytes.clone()));
            println!("{}", hex(nan_wide.encode()));
            println!(
                "{}",
                hex(Wide::new(0, 0, f64::NAN, f64::NAN, Arc::new(vec![f64::NAN, 0.0])).encode())
            );
            POINT__BYTE_SIZE.set(4).unwrap_or_else(|_| panic!());
            SHAPE__BYTE_SIZE
                .set(18i32.wrapping_add(Point::byte_size().wrapping_mul(3)))
                .unwrap_or_else(|_| panic!());
            let shape = Shape::new(
                true,
                258,
                Point::new(-1, 2),
                Arc::new(vec![Point::new(1, 0), Point::new(0, -2)]),
                bytes_of(Arc::new(vec![65, 66, 67])),
                Arc::new(vec![1, 256, 65535]),
                Arc::new(vec![false, true]),
            );
            SHAPE_BYTES.set(shape.encode()).unwrap_or_else(|_| panic!());
            println!("Shape {}: {}", Shape::byte_size(), hex(shape_bytes()));
            let shape_back = Shape::decode(shape_bytes(), 0).unwrap_or_else(|_| panic!());
            println!(
                "{} {} {},{} {} {} {} {}",
                shape_back.0.closed,
                shape_back.0.id,
                shape_back.0.origin.0.x,
                shape_back.0.origin.0.y,
                temper_core::ListedTrait::get(&shape_back.0.corners, 1).0.y,
                hex(shape_back.0.tag.clone()),
                temper_core::ListedTrait::get(&shape_back.0.weights, 2),
                temper_core::ListedTrait::get(&shape_back.0.flags, 1)
            );
            println!("again: {}", shape_back.encode() == shape_bytes());
            let point = Point::decode(bytes_of(Arc::new(vec![9, 9, 1, 0, 2, 0])), 2)
                .unwrap_or_else(|_| panic!());
            println!("point at 2: {},{}", point.0.x, point.0.y);
            println!(
                "short: {}",
                try_shape(temper_core::bytes::slice(&shape_bytes(), 0, 29))
            );
            println!(
                "at the end: {}",
                (|| {
                    Point::decode(int_bytes.clone(), temper_core::bytes::len(&int_bytes))?;
                    Ok::<_, temper_core::Error>(Arc::new("decoded".to_string()))
                })()
                .unwrap_or_else(|_| Arc::new("failed".to_string()))
            );
            println!("bad Boolean: {}", try_shape(changed(0, 2)));
            println!("checked padding: {}", try_shape(changed(5, 1)));
            println!("checked trailing padding: {}", try_shape(changed(29, 1)));
            println!("unchecked padding: {}", try_shape(changed(1, 7)));
            let longer = bytes_of(Arc::new(vec![1, 2, 3, 4, 5]));
            println!(
                "exact, extra byte: {}",
                (|| {
                    Point::decode_exact(longer.clone())?;
                    Ok::<_, temper_core::Error>(Arc::new("decoded".to_string()))
                })()
                .unwrap_or_else(|_| Arc::new("failed".to_string()))
            );
            println!(
                "prefix of longer: {}",
                Point::decode(longer.clone(), 0)
                    .unwrap_or_else(|_| panic!())
                    .0
                    .y
            );
            MARKER__BYTE_SIZE.set(0).unwrap_or_else(|_| panic!());
            println!(
                "no bytes, at the end: {} {}",
                Marker::byte_size(),
                (|| {
                    Marker::decode(int_bytes.clone(), temper_core::bytes::len(&int_bytes))?;
                    Ok::<_, temper_core::Error>(Arc::new("decoded".to_string()))
                })()
                .unwrap_or_else(|_| Arc::new("failed".to_string()))
            );
            IHDR__BYTE_SIZE.set(13).unwrap_or_else(|_| panic!());
            let chunk = bytes_of(Arc::new(vec![0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0]));
            let ihdr = Ihdr::decode_exact(chunk.clone()).unwrap_or_else(|_| panic!());
            println!(
                "IHDR {}: {} x {}, depth {}, color type {}, interlace {}",
                Ihdr::byte_size(),
                ihdr.0.width,
                ihdr.0.height,
                ihdr.0.bit_depth,
                ihdr.0.color_type,
                ihdr.0.interlace_method
            );
            println!(
                "{} {} {}",
                hex(ihdr.encode()),
                ihdr.encode() == ihdr_by_hand(ihdr.clone()),
                ihdr.encode() == chunk.clone()
            );
            WASM_PREAMBLE__BYTE_SIZE.set(8).unwrap_or_else(|_| panic!());
            WASM_MAGIC
                .set(bytes_of(Arc::new(vec![0, 97, 115, 109])))
                .unwrap_or_else(|_| panic!());
            let module = bytes_of(Arc::new(vec![0, 97, 115, 109, 1, 0, 0, 0, 1, 4]));
            let preamble = WasmPreamble::decode(module.clone(), 0).unwrap_or_else(|_| panic!());
            println!(
                "wasm {} {} version {}",
                is_wasm(module.clone()),
                is_wasm(chunk.clone()),
                preamble.0.version
            );
            println!(
                "{}",
                hex(WasmPreamble::new(preamble.0.magic.clone(), 1).encode())
            );
            AFTER__BYTE_SIZE.set(2).unwrap_or_else(|_| panic!());
            BEFORE__BYTE_SIZE
                .set(1i32.wrapping_add(After::byte_size()))
                .unwrap_or_else(|_| panic!());
            let before = Before::new(1, After::new(2));
            let before_back = Before::decode_exact(before.encode()).unwrap_or_else(|_| panic!());
            println!(
                "Before {}: {} {}",
                Before::byte_size(),
                hex(before.encode()),
                before_back.0.after.0.n
            );
            PADDED__BYTE_SIZE.set(7).unwrap_or_else(|_| panic!());
            let padded = Padded::new(Arc::new(vec![true, false]));
            PADDED_BYTES
                .set(padded.encode())
                .unwrap_or_else(|_| panic!());
            println!("Padded {}: {}", Padded::byte_size(), hex(padded_bytes()));
            println!("wide checked padding: {}", padded_changed(2));
            println!("bad Boolean in a list: {}", padded_changed(4));
            println!("unchecked trailing padding: {}", padded_changed(6));
            let too_wide = Ihdr::new(4294967296, 78, 8, 6, 0, 0, 0);
            println!("made {}", too_wide.0.width);
            Ok(())
        })
        .clone()
}

pub(crate) fn hex(b: Arc<[u8]>) -> Arc<String> {
    let out = Arc::new(std::sync::RwLock::new(String::new()));
    {
        let mut i: i32 = 0;
        while i < temper_core::bytes::len(&b) {
            let v = temper_core::bytes::get(&b, i);
            if v < 16 {
                temper_core::string::builder::append(&out, Arc::new("0".to_string()));
            }
            temper_core::string::builder::append(&out, temper_core::int_to_string(v, Some(16)));
            i = i.wrapping_add(1);
        }
    }
    temper_core::string::builder::to_string(&out)
}

pub(crate) fn bytes_of(values: impl temper_core::ToList<i32>) -> Arc<[u8]> {
    let values = values.to_list();
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    {
        let length = temper_core::ListedTrait::len(&values);
        let mut i: i32 = 0;
        while i < length {
            let v = temper_core::ListedTrait::get(&values, i);
            i = i.wrapping_add(1);
            temper_core::bytes::builder::append_u8(&b, v);
        }
    }
    temper_core::bytes::builder::to_bytes(&b)
}

struct IntsStruct {
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    g: i64,
    h: i64,
}

#[derive(Clone)]
pub(crate) struct Ints(Arc<IntsStruct>);

static INTS__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Ints {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| INTS__BYTE_SIZE.get())
    }

    pub fn new(a: i32, b: i32, c: i32, d: i32, e: i32, f: i32, g: i64, h: i64) -> Ints {
        if a < 0 || a > 255 {
            panic!("value {a} out of range for u8");
        }
        let a_ = a;
        if b < -128 || b > 127 {
            panic!("value {b} out of range for i8");
        }
        let b_ = b;
        if c < 0 || c > 65535 {
            panic!("value {c} out of range for u16");
        }
        let c_ = c;
        if d < -32768 || d > 32767 {
            panic!("value {d} out of range for i16");
        }
        let d_ = d;
        let e_ = e;
        let f_ = f;
        if g < 0 || g > 4294967295 {
            panic!("value {g} out of range for u32");
        }
        let g_ = g;
        if h < 0 || h > 4294967295 {
            panic!("value {h} out of range for u32");
        }
        Ints(Arc::new(IntsStruct {
            a: a_,
            b: b_,
            c: c_,
            d: d_,
            e: e_,
            f: f_,
            g: g_,
            h,
        }))
    }

    pub fn encode_to(value: Ints, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_u8(&out, value.0.a);
        temper_core::bytes::builder::append_i8(&out, value.0.b);
        temper_core::bytes::builder::append_u16_be(&out, value.0.c);
        temper_core::bytes::builder::append_i16_le(&out, value.0.d);
        temper_core::bytes::builder::append_i32_be(&out, value.0.e);
        temper_core::bytes::builder::append_i32_le(&out, value.0.f);
        temper_core::bytes::builder::append_u32_be(&out, value.0.g);
        temper_core::bytes::builder::append_u32_le(&out, value.0.h);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Ints> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 22 {
            Ints::truncated()?;
        }
        let a2 = temper_core::bytes::get(&bytes, offset);
        let b2 = temper_core::bytes::get_i8(&bytes, offset.wrapping_add(1));
        let c2 = temper_core::bytes::get_u16_be(&bytes, offset.wrapping_add(2));
        let d2 = temper_core::bytes::get_i16_le(&bytes, offset.wrapping_add(4));
        let e2 = temper_core::bytes::get_i32_be(&bytes, offset.wrapping_add(6));
        let f2 = temper_core::bytes::get_i32_le(&bytes, offset.wrapping_add(10));
        let g2 = temper_core::bytes::get_u32_be(&bytes, offset.wrapping_add(14));
        let h2 = temper_core::bytes::get_u32_le(&bytes, offset.wrapping_add(18));
        Ok(Ints::new(a2, b2, c2, d2, e2, f2, g2, h2))
    }

    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Ints> {
        if temper_core::bytes::len(&bytes) > 22 {
            Ints::extra_bytes()?;
        }
        Ints::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Ints::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Ints, []);

struct WideStruct {
    a: i64,
    b: i64,
    c: f64,
    d: f64,
    e: temper_core::List<f64>,
}

#[derive(Clone)]
pub(crate) struct Wide(Arc<WideStruct>);

static WIDE__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Wide {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| WIDE__BYTE_SIZE.get())
    }

    pub fn new(a: i64, b: i64, c: f64, d: f64, e: impl temper_core::ToList<f64>) -> Wide {
        let e = e.to_list();
        let a_ = a;
        let b_ = b;
        let rounded = temper_core::float64::round_to_float32(c);
        if temper_core::float64::cmp(rounded, 3.4028234663852886e38) > 0
            && temper_core::float64::cmp(c, rounded) < 0
        {
            panic!(
                "value {} out of range for f32",
                temper_core::float64::to_string(c)
            );
        }
        if temper_core::float64::cmp(rounded, -3.4028234663852886e38) < 0
            && temper_core::float64::cmp(c, rounded) > 0
        {
            panic!(
                "value {} out of range for f32",
                temper_core::float64::to_string(c)
            );
        }
        let c_ = rounded;
        let d_ = d;
        if temper_core::ListedTrait::len(&e) != 2 {
            panic!(
                "Wide.e needs length 2, not {}",
                temper_core::ListedTrait::len(&e)
            );
        }
        {
            let length = temper_core::ListedTrait::len(&e);
            let mut i: i32 = 0;
            while i < length {
                let e2 = temper_core::ListedTrait::get(&e, i);
                i = i.wrapping_add(1);
                let rounded2 = temper_core::float64::round_to_float32(e2);
                if temper_core::float64::cmp(rounded2, 3.4028234663852886e38) > 0
                    && temper_core::float64::cmp(e2, rounded2) < 0
                {
                    panic!(
                        "value {} out of range for f32",
                        temper_core::float64::to_string(e2)
                    );
                }
                if temper_core::float64::cmp(rounded2, -3.4028234663852886e38) < 0
                    && temper_core::float64::cmp(e2, rounded2) > 0
                {
                    panic!(
                        "value {} out of range for f32",
                        temper_core::float64::to_string(e2)
                    );
                }
            }
        }
        Wide(Arc::new(WideStruct {
            a: a_,
            b: b_,
            c: c_,
            d: d_,
            e: temper_core::listed::map(
                &e,
                &(|e2: f64| temper_core::float64::round_to_float32(e2)),
            ),
        }))
    }

    pub fn encode_to(value: Wide, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_i64_le(&out, value.0.a);
        temper_core::bytes::builder::append_i64_le(&out, value.0.b);
        temper_core::bytes::builder::append_f32_le(&out, value.0.c);
        temper_core::bytes::builder::append_f64_be(&out, value.0.d);
        let list: temper_core::List<f64> = value.0.e.clone();
        let length = temper_core::ListedTrait::len(&list);
        let mut i: i32 = 0;
        while i < length {
            let e2 = temper_core::ListedTrait::get(&list, i);
            i = i.wrapping_add(1);
            temper_core::bytes::builder::append_f32_be(&out, e2);
        }
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Wide> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 36 {
            Wide::truncated()?;
        }
        let a2 = temper_core::bytes::get_i64_le(&bytes, offset);
        let b2 = temper_core::bytes::get_i64_le(&bytes, offset.wrapping_add(8));
        let c2 = temper_core::bytes::get_f32_le(&bytes, offset.wrapping_add(16));
        let d2 = temper_core::bytes::get_f64_be(&bytes, offset.wrapping_add(20));
        let e_builder: temper_core::ListBuilder<f64> = temper_core::listed::new_builder();
        {
            let mut i2: i32 = 0;
            while i2 < 2 {
                let item = temper_core::bytes::get_f32_be(
                    &bytes,
                    offset.wrapping_add(28).wrapping_add(i2.wrapping_mul(4)),
                );
                temper_core::listed::add(&e_builder, item, None);
                i2 = i2.wrapping_add(1);
            }
        }
        let e2: temper_core::List<f64> = temper_core::ListedTrait::to_list(&e_builder);
        Ok(Wide::new(a2, b2, c2, d2, e2.clone()))
    }

    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Wide> {
        if temper_core::bytes::len(&bytes) > 36 {
            Wide::extra_bytes()?;
        }
        Wide::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Wide::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Wide, []);

struct PointStruct {
    x: i32,
    y: i32,
}

#[derive(Clone)]
pub(crate) struct Point(Arc<PointStruct>);

static POINT__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Point {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| POINT__BYTE_SIZE.get())
    }

    pub fn new(x: i32, y: i32) -> Point {
        if x < -32768 || x > 32767 {
            panic!("value {x} out of range for i16");
        }
        let x_ = x;
        if y < -32768 || y > 32767 {
            panic!("value {y} out of range for i16");
        }
        Point(Arc::new(PointStruct { x: x_, y }))
    }

    pub fn encode_to(value: Point, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_i16_le(&out, value.0.x);
        temper_core::bytes::builder::append_i16_le(&out, value.0.y);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Point> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 4 {
            Point::truncated()?;
        }
        let x2 = temper_core::bytes::get_i16_le(&bytes, offset);
        let y2 = temper_core::bytes::get_i16_le(&bytes, offset.wrapping_add(2));
        Ok(Point::new(x2, y2))
    }

    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Point> {
        if temper_core::bytes::len(&bytes) > 4 {
            Point::extra_bytes()?;
        }
        Point::decode(bytes.clone(), 0)
    }

    #[allow(dead_code)]
    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Point::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Point, []);

struct ShapeStruct {
    closed: bool,
    id: i32,
    origin: Point,
    corners: temper_core::List<Point>,
    tag: Arc<[u8]>,
    weights: temper_core::List<i32>,
    flags: temper_core::List<bool>,
}

#[derive(Clone)]
pub(crate) struct Shape(Arc<ShapeStruct>);

static SHAPE__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Shape {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| SHAPE__BYTE_SIZE.get())
    }

    pub fn new(
        closed: bool,
        id: i32,
        origin: Point,
        corners: impl temper_core::ToList<Point>,
        tag: Arc<[u8]>,
        weights: impl temper_core::ToList<i32>,
        flags: impl temper_core::ToList<bool>,
    ) -> Shape {
        let corners = corners.to_list();
        let weights = weights.to_list();
        let flags = flags.to_list();
        let closed_ = closed;
        if id < 0 || id > 65535 {
            panic!("value {id} out of range for u16");
        }
        let id_ = id;
        let origin_ = origin;
        if temper_core::ListedTrait::len(&corners) != 2 {
            panic!(
                "Shape.corners needs length 2, not {}",
                temper_core::ListedTrait::len(&corners)
            );
        }
        let corners_ = corners.clone();
        if temper_core::bytes::len(&tag) != 3 {
            panic!(
                "Shape.tag needs length 3, not {}",
                temper_core::bytes::len(&tag)
            );
        }
        let tag_ = tag.clone();
        if temper_core::ListedTrait::len(&weights) != 3 {
            panic!(
                "Shape.weights needs length 3, not {}",
                temper_core::ListedTrait::len(&weights)
            );
        }
        {
            let length = temper_core::ListedTrait::len(&weights);
            let mut i: i32 = 0;
            while i < length {
                let e2 = temper_core::ListedTrait::get(&weights, i);
                i = i.wrapping_add(1);
                if e2 < 0 || e2 > 65535 {
                    panic!("value {e2} out of range for u16");
                }
            }
        }
        let weights_ = weights.clone();
        if temper_core::ListedTrait::len(&flags) != 2 {
            panic!(
                "Shape.flags needs length 2, not {}",
                temper_core::ListedTrait::len(&flags)
            );
        }
        Shape(Arc::new(ShapeStruct {
            closed: closed_,
            id: id_,
            origin: origin_.clone(),
            corners: corners_.clone(),
            tag: tag_.clone(),
            weights: weights_.clone(),
            flags: flags.clone(),
        }))
    }

    pub fn encode_to(value: Shape, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_u8(&out, if value.0.closed { 1 } else { 0 });
        {
            let mut i: i32 = 0;
            while i < 2 {
                temper_core::bytes::builder::append_u8(&out, 0);
                i = i.wrapping_add(1);
            }
        }
        temper_core::bytes::builder::append_u16_be(&out, value.0.id);
        temper_core::bytes::builder::append_u8(&out, 0);
        Point::encode_to(value.0.origin.clone(), out.clone());
        {
            let list: temper_core::List<Point> = value.0.corners.clone();
            let length = temper_core::ListedTrait::len(&list);
            let mut i: i32 = 0;
            while i < length {
                let e = temper_core::ListedTrait::get(&list, i);
                i = i.wrapping_add(1);
                Point::encode_to(e.clone(), out.clone());
            }
        }
        temper_core::bytes::builder::append(&out, value.0.tag.clone());
        {
            let list: temper_core::List<i32> = value.0.weights.clone();
            let length = temper_core::ListedTrait::len(&list);
            let mut i: i32 = 0;
            while i < length {
                let e2 = temper_core::ListedTrait::get(&list, i);
                i = i.wrapping_add(1);
                temper_core::bytes::builder::append_u16_le(&out, e2);
            }
        }
        {
            let list: temper_core::List<bool> = value.0.flags.clone();
            let length = temper_core::ListedTrait::len(&list);
            let mut i: i32 = 0;
            while i < length {
                let e3 = temper_core::ListedTrait::get(&list, i);
                i = i.wrapping_add(1);
                temper_core::bytes::builder::append_u8(&out, if e3 { 1 } else { 0 });
            }
        }
        temper_core::bytes::builder::append_u8(&out, 0);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Shape> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < Shape::byte_size() {
            Shape::truncated()?;
        }
        let byte = temper_core::bytes::get(&bytes, offset);
        if byte > 1 {
            Shape::bad_boolean()?;
        }
        let closed2 = byte == 1;
        let id2 = temper_core::bytes::get_u16_be(&bytes, offset.wrapping_add(3));
        if temper_core::bytes::get(&bytes, offset.wrapping_add(5)) != 0 {
            Shape::bad_padding()?;
        }
        let origin2 = Point::decode(bytes.clone(), offset.wrapping_add(6))?;
        let corners_builder: temper_core::ListBuilder<Point> = temper_core::listed::new_builder();
        {
            let mut i2: i32 = 0;
            while i2 < 2 {
                let item = Point::decode(
                    bytes.clone(),
                    offset
                        .wrapping_add(6)
                        .wrapping_add(Point::byte_size())
                        .wrapping_add(i2.wrapping_mul(Point::byte_size())),
                )?;
                temper_core::listed::add(&corners_builder, item.clone(), None);
                i2 = i2.wrapping_add(1);
            }
        }
        let corners2: temper_core::List<Point> =
            temper_core::ListedTrait::to_list(&corners_builder);
        let tag2 = temper_core::bytes::slice(
            &bytes,
            offset
                .wrapping_add(6)
                .wrapping_add(Point::byte_size().wrapping_mul(3)),
            offset
                .wrapping_add(6)
                .wrapping_add(Point::byte_size().wrapping_mul(3))
                .wrapping_add(3),
        );
        let weights_builder: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
        {
            let mut i3: i32 = 0;
            while i3 < 3 {
                let item2 = temper_core::bytes::get_u16_le(
                    &bytes,
                    offset
                        .wrapping_add(9)
                        .wrapping_add(Point::byte_size().wrapping_mul(3))
                        .wrapping_add(i3.wrapping_mul(2)),
                );
                temper_core::listed::add(&weights_builder, item2, None);
                i3 = i3.wrapping_add(1);
            }
        }
        let weights2: temper_core::List<i32> = temper_core::ListedTrait::to_list(&weights_builder);
        let flags_builder: temper_core::ListBuilder<bool> = temper_core::listed::new_builder();
        {
            let mut i4: i32 = 0;
            while i4 < 2 {
                let byte2 = temper_core::bytes::get(
                    &bytes,
                    offset
                        .wrapping_add(15)
                        .wrapping_add(Point::byte_size().wrapping_mul(3))
                        .wrapping_add(i4.wrapping_mul(1)),
                );
                if byte2 > 1 {
                    Shape::bad_boolean()?;
                }
                let item3 = byte2 == 1;
                temper_core::listed::add(&flags_builder, item3, None);
                i4 = i4.wrapping_add(1);
            }
        }
        let flags2: temper_core::List<bool> = temper_core::ListedTrait::to_list(&flags_builder);
        if temper_core::bytes::get(
            &bytes,
            offset
                .wrapping_add(17)
                .wrapping_add(Point::byte_size().wrapping_mul(3)),
        ) != 0
        {
            Shape::bad_padding()?;
        }
        Ok(Shape::new(
            closed2,
            id2,
            origin2.clone(),
            corners2.clone(),
            tag2.clone(),
            weights2.clone(),
            flags2.clone(),
        ))
    }

    #[allow(dead_code)]
    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Shape> {
        if temper_core::bytes::len(&bytes) > Shape::byte_size() {
            Shape::extra_bytes()?;
        }
        Shape::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Shape::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn bad_boolean() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn bad_padding() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Shape, []);

static SHAPE_BYTES: OnceLock<Arc<[u8]>> = OnceLock::new();

pub(crate) fn shape_bytes() -> Arc<[u8]> {
    crate::support::initialized(|| SHAPE_BYTES.get()).clone()
}

pub(crate) fn try_shape(b: Arc<[u8]>) -> Arc<String> {
    let decoded =
        (|| Ok::<_, temper_core::Error>(Some(Shape::decode(b.clone(), 0)?)))().unwrap_or(None);
    if let Some(decoded) = &decoded {
        hex(decoded.encode())
    } else {
        Arc::new("failed".to_string())
    }
}

pub(crate) fn changed(at: i32, value: i32) -> Arc<[u8]> {
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    temper_core::bytes::builder::append(&b, shape_bytes());
    temper_core::bytes::builder::set_u8(&b, at, value);
    temper_core::bytes::builder::to_bytes(&b)
}

struct MarkerStruct {}

#[derive(Clone)]
pub(crate) struct Marker(Arc<MarkerStruct>);

static MARKER__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Marker {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| MARKER__BYTE_SIZE.get())
    }

    pub fn new() -> Marker {
        Marker(Arc::new(MarkerStruct {}))
    }

    #[allow(dead_code)]
    pub fn encode_to(_value: Marker, _out: Arc<std::sync::RwLock<Vec<u8>>>) {}

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Marker> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 0 {
            Marker::truncated()?;
        }
        Ok(Marker::new())
    }

    #[allow(dead_code)]
    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Marker> {
        if temper_core::bytes::len(&bytes) > 0 {
            Marker::extra_bytes()?;
        }
        Marker::decode(bytes.clone(), 0)
    }

    #[allow(dead_code)]
    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Marker::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Marker, []);

struct IhdrStruct {
    width: i64,
    height: i64,
    bit_depth: i32,
    color_type: i32,
    compression_method: i32,
    filter_method: i32,
    interlace_method: i32,
}

#[derive(Clone)]
pub(crate) struct Ihdr(Arc<IhdrStruct>);

static IHDR__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Ihdr {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| IHDR__BYTE_SIZE.get())
    }

    pub fn new(
        width: i64,
        height: i64,
        bit_depth: i32,
        color_type: i32,
        compression_method: i32,
        filter_method: i32,
        interlace_method: i32,
    ) -> Ihdr {
        if width < 0 || width > 4294967295 {
            panic!("value {width} out of range for u32");
        }
        let width_ = width;
        if height < 0 || height > 4294967295 {
            panic!("value {height} out of range for u32");
        }
        let height_ = height;
        if bit_depth < 0 || bit_depth > 255 {
            panic!("value {bit_depth} out of range for u8");
        }
        let bit_depth_ = bit_depth;
        if color_type < 0 || color_type > 255 {
            panic!("value {color_type} out of range for u8");
        }
        let color_type_ = color_type;
        if compression_method < 0 || compression_method > 255 {
            panic!("value {compression_method} out of range for u8");
        }
        let compression_method_ = compression_method;
        if filter_method < 0 || filter_method > 255 {
            panic!("value {filter_method} out of range for u8");
        }
        let filter_method_ = filter_method;
        if interlace_method < 0 || interlace_method > 255 {
            panic!("value {interlace_method} out of range for u8");
        }
        Ihdr(Arc::new(IhdrStruct {
            width: width_,
            height: height_,
            bit_depth: bit_depth_,
            color_type: color_type_,
            compression_method: compression_method_,
            filter_method: filter_method_,
            interlace_method,
        }))
    }

    pub fn encode_to(value: Ihdr, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_u32_be(&out, value.0.width);
        temper_core::bytes::builder::append_u32_be(&out, value.0.height);
        temper_core::bytes::builder::append_u8(&out, value.0.bit_depth);
        temper_core::bytes::builder::append_u8(&out, value.0.color_type);
        temper_core::bytes::builder::append_u8(&out, value.0.compression_method);
        temper_core::bytes::builder::append_u8(&out, value.0.filter_method);
        temper_core::bytes::builder::append_u8(&out, value.0.interlace_method);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Ihdr> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 13 {
            Ihdr::truncated()?;
        }
        let width2 = temper_core::bytes::get_u32_be(&bytes, offset);
        let height2 = temper_core::bytes::get_u32_be(&bytes, offset.wrapping_add(4));
        let bit_depth2 = temper_core::bytes::get(&bytes, offset.wrapping_add(8));
        let color_type2 = temper_core::bytes::get(&bytes, offset.wrapping_add(9));
        let compression_method2 = temper_core::bytes::get(&bytes, offset.wrapping_add(10));
        let filter_method2 = temper_core::bytes::get(&bytes, offset.wrapping_add(11));
        let interlace_method2 = temper_core::bytes::get(&bytes, offset.wrapping_add(12));
        Ok(Ihdr::new(
            width2,
            height2,
            bit_depth2,
            color_type2,
            compression_method2,
            filter_method2,
            interlace_method2,
        ))
    }

    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Ihdr> {
        if temper_core::bytes::len(&bytes) > 13 {
            Ihdr::extra_bytes()?;
        }
        Ihdr::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Ihdr::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Ihdr, []);

pub(crate) fn ihdr_by_hand(h: Ihdr) -> Arc<[u8]> {
    let out = Arc::new(std::sync::RwLock::new(Vec::new()));
    temper_core::bytes::builder::append_u32_be(&out, h.0.width);
    temper_core::bytes::builder::append_u32_be(&out, h.0.height);
    temper_core::bytes::builder::append_u8(&out, h.0.bit_depth);
    temper_core::bytes::builder::append_u8(&out, h.0.color_type);
    temper_core::bytes::builder::append_u8(&out, h.0.compression_method);
    temper_core::bytes::builder::append_u8(&out, h.0.filter_method);
    temper_core::bytes::builder::append_u8(&out, h.0.interlace_method);
    temper_core::bytes::builder::to_bytes(&out)
}

struct WasmPreambleStruct {
    magic: Arc<[u8]>,
    version: i64,
}

#[derive(Clone)]
pub(crate) struct WasmPreamble(Arc<WasmPreambleStruct>);

static WASM_PREAMBLE__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl WasmPreamble {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| WASM_PREAMBLE__BYTE_SIZE.get())
    }

    pub fn new(magic: Arc<[u8]>, version: i64) -> WasmPreamble {
        if temper_core::bytes::len(&magic) != 4 {
            panic!(
                "WasmPreamble.magic needs length 4, not {}",
                temper_core::bytes::len(&magic)
            );
        }
        let magic_ = magic.clone();
        if version < 0 || version > 4294967295 {
            panic!("value {version} out of range for u32");
        }
        WasmPreamble(Arc::new(WasmPreambleStruct {
            magic: magic_.clone(),
            version,
        }))
    }

    pub fn encode_to(value: WasmPreamble, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append(&out, value.0.magic.clone());
        temper_core::bytes::builder::append_u32_le(&out, value.0.version);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<WasmPreamble> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 8 {
            WasmPreamble::truncated()?;
        }
        let magic2 = temper_core::bytes::slice(&bytes, offset, offset.wrapping_add(4));
        let version2 = temper_core::bytes::get_u32_le(&bytes, offset.wrapping_add(4));
        Ok(WasmPreamble::new(magic2.clone(), version2))
    }

    #[allow(dead_code)]
    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<WasmPreamble> {
        if temper_core::bytes::len(&bytes) > 8 {
            WasmPreamble::extra_bytes()?;
        }
        WasmPreamble::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        WasmPreamble::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(WasmPreamble, []);

static WASM_MAGIC: OnceLock<Arc<[u8]>> = OnceLock::new();

pub(crate) fn wasm_magic() -> Arc<[u8]> {
    crate::support::initialized(|| WASM_MAGIC.get()).clone()
}

pub(crate) fn is_wasm(b: Arc<[u8]>) -> bool {
    if temper_core::bytes::len(&b) >= WasmPreamble::byte_size() {
        WasmPreamble::decode(b.clone(), 0)
            .unwrap_or_else(|_| panic!())
            .0
            .magic
            .clone()
            == wasm_magic()
    } else {
        false
    }
}

struct AfterStruct {
    n: i32,
}

#[derive(Clone)]
pub(crate) struct After(Arc<AfterStruct>);

static AFTER__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl After {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| AFTER__BYTE_SIZE.get())
    }

    pub fn new(n: i32) -> After {
        if n < 0 || n > 65535 {
            panic!("value {n} out of range for u16");
        }
        After(Arc::new(AfterStruct { n }))
    }

    pub fn encode_to(value: After, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_u16_be(&out, value.0.n);
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<After> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 2 {
            After::truncated()?;
        }
        let n2 = temper_core::bytes::get_u16_be(&bytes, offset);
        Ok(After::new(n2))
    }

    #[allow(dead_code)]
    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<After> {
        if temper_core::bytes::len(&bytes) > 2 {
            After::extra_bytes()?;
        }
        After::decode(bytes.clone(), 0)
    }

    #[allow(dead_code)]
    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        After::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(After, []);

struct BeforeStruct {
    tag: i32,
    after: After,
}

#[derive(Clone)]
pub(crate) struct Before(Arc<BeforeStruct>);

static BEFORE__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Before {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| BEFORE__BYTE_SIZE.get())
    }

    pub fn new(tag: i32, after: After) -> Before {
        if tag < 0 || tag > 255 {
            panic!("value {tag} out of range for u8");
        }
        Before(Arc::new(BeforeStruct { tag, after }))
    }

    pub fn encode_to(value: Before, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        temper_core::bytes::builder::append_u8(&out, value.0.tag);
        After::encode_to(value.0.after.clone(), out.clone());
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Before> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < Before::byte_size() {
            Before::truncated()?;
        }
        let tag2 = temper_core::bytes::get(&bytes, offset);
        let after2 = After::decode(bytes.clone(), offset.wrapping_add(1))?;
        Ok(Before::new(tag2, after2.clone()))
    }

    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Before> {
        if temper_core::bytes::len(&bytes) > Before::byte_size() {
            Before::extra_bytes()?;
        }
        Before::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Before::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Before, []);

struct PaddedStruct {
    flags: temper_core::List<bool>,
}

#[derive(Clone)]
pub(crate) struct Padded(Arc<PaddedStruct>);

static PADDED__BYTE_SIZE: OnceLock<i32> = OnceLock::new();

impl Padded {
    pub fn byte_size() -> i32 {
        *crate::support::initialized(|| PADDED__BYTE_SIZE.get())
    }

    pub fn new(flags: impl temper_core::ToList<bool>) -> Padded {
        let flags = flags.to_list();
        if temper_core::ListedTrait::len(&flags) != 2 {
            panic!(
                "Padded.flags needs length 2, not {}",
                temper_core::ListedTrait::len(&flags)
            );
        }
        Padded(Arc::new(PaddedStruct {
            flags: flags.clone(),
        }))
    }

    pub fn encode_to(value: Padded, out: Arc<std::sync::RwLock<Vec<u8>>>) {
        {
            let mut i: i32 = 0;
            while i < 3 {
                temper_core::bytes::builder::append_u8(&out, 0);
                i = i.wrapping_add(1);
            }
        }
        {
            let list: temper_core::List<bool> = value.0.flags.clone();
            let length = temper_core::ListedTrait::len(&list);
            let mut i: i32 = 0;
            while i < length {
                let e = temper_core::ListedTrait::get(&list, i);
                i = i.wrapping_add(1);
                temper_core::bytes::builder::append_u8(&out, if e { 1 } else { 0 });
            }
        }
        let mut i: i32 = 0;
        while i < 2 {
            temper_core::bytes::builder::append_u8(&out, 0);
            i = i.wrapping_add(1);
        }
    }

    pub fn decode(bytes: Arc<[u8]>, offset: i32) -> temper_core::Result<Padded> {
        if offset < 0 {
            panic!(
                "index {offset} out of bounds for length {}",
                temper_core::bytes::len(&bytes)
            );
        }
        if temper_core::bytes::len(&bytes).wrapping_sub(offset) < 7 {
            Padded::truncated()?;
        }
        {
            let mut i2: i32 = 0;
            while i2 < 3 {
                if temper_core::bytes::get(&bytes, offset.wrapping_add(i2)) != 0 {
                    Padded::bad_padding()?;
                }
                i2 = i2.wrapping_add(1);
            }
        }
        let flags_builder: temper_core::ListBuilder<bool> = temper_core::listed::new_builder();
        {
            let mut i3: i32 = 0;
            while i3 < 2 {
                let byte = temper_core::bytes::get(
                    &bytes,
                    offset.wrapping_add(3).wrapping_add(i3.wrapping_mul(1)),
                );
                if byte > 1 {
                    Padded::bad_boolean()?;
                }
                let item = byte == 1;
                temper_core::listed::add(&flags_builder, item, None);
                i3 = i3.wrapping_add(1);
            }
        }
        let flags2: temper_core::List<bool> = temper_core::ListedTrait::to_list(&flags_builder);
        Ok(Padded::new(flags2.clone()))
    }

    #[allow(dead_code)]
    pub fn decode_exact(bytes: Arc<[u8]>) -> temper_core::Result<Padded> {
        if temper_core::bytes::len(&bytes) > 7 {
            Padded::extra_bytes()?;
        }
        Padded::decode(bytes.clone(), 0)
    }

    pub fn encode(&self) -> Arc<[u8]> {
        let out = Arc::new(std::sync::RwLock::new(Vec::new()));
        Padded::encode_to(self.clone(), out.clone());
        temper_core::bytes::builder::to_bytes(&out)
    }

    fn truncated() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn extra_bytes() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn bad_boolean() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }

    fn bad_padding() -> temper_core::Result<()> {
        Err(temper_core::Error::new())
    }
}

temper_core::impl_any_value_trait!(Padded, []);

static PADDED_BYTES: OnceLock<Arc<[u8]>> = OnceLock::new();

pub(crate) fn padded_bytes() -> Arc<[u8]> {
    crate::support::initialized(|| PADDED_BYTES.get()).clone()
}

pub(crate) fn padded_changed(at: i32) -> Arc<String> {
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    temper_core::bytes::builder::append(&b, padded_bytes());
    temper_core::bytes::builder::set_u8(&b, at, 9);
    let decoded = (|| {
        Ok::<_, temper_core::Error>(Some(Padded::decode(
            temper_core::bytes::builder::to_bytes(&b),
            0,
        )?))
    })()
    .unwrap_or(None);
    if let Some(decoded) = &decoded {
        hex(decoded.encode())
    } else {
        Arc::new("failed".to_string())
    }
}

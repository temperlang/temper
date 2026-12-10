use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let bytes = std::sync::Arc::<[u8]>::from(vec![
                0u8, 1u8, 127u8, 128u8, 255u8, 128u8, 255u8, 0u8, 1u8, 127u8,
            ]);
            let bytes2 = std::sync::Arc::<[u8]>::from(vec![
                0u8, 0u8, 0u8, 0u8, 0u8, 1u8, 1u8, 0u8, 18u8, 52u8, 52u8, 18u8, 127u8, 255u8, 255u8,
                127u8, 128u8, 0u8, 0u8, 128u8, 255u8, 255u8, 255u8, 255u8,
            ]);
            let bytes3 = std::sync::Arc::<[u8]>::from(vec![
                128u8, 0u8, 0u8, 128u8, 255u8, 255u8, 255u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8,
                1u8, 0u8, 127u8, 255u8, 255u8, 127u8,
            ]);
            let bytes4 = std::sync::Arc::<[u8]>::from(vec![
                128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8,
                1u8, 0u8, 0u8, 0u8, 18u8, 52u8, 86u8, 120u8, 120u8, 86u8, 52u8, 18u8, 127u8, 255u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 127u8,
            ]);
            let bytes5 = std::sync::Arc::<[u8]>::from(vec![
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8, 1u8, 0u8, 0u8, 0u8,
                18u8, 52u8, 86u8, 120u8, 120u8, 86u8, 52u8, 18u8, 128u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                0u8, 128u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8,
            ]);
            let bytes6 = std::sync::Arc::<[u8]>::from(vec![
                128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8,
                128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                1u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8,
                1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8, 35u8, 69u8, 103u8, 137u8, 171u8, 205u8,
                239u8, 239u8, 205u8, 171u8, 137u8, 103u8, 69u8, 35u8, 1u8, 1u8, 35u8, 69u8, 103u8,
                137u8, 171u8, 205u8, 239u8, 239u8, 205u8, 171u8, 137u8, 103u8, 69u8, 35u8, 1u8,
                127u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 127u8, 127u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 127u8,
            ]);
            let bytes7 = std::sync::Arc::<[u8]>::from(vec![
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8,
                63u8, 128u8, 0u8, 0u8, 0u8, 0u8, 128u8, 63u8, 191u8, 192u8, 0u8, 0u8, 0u8, 0u8,
                192u8, 191u8, 62u8, 170u8, 170u8, 171u8, 171u8, 170u8, 170u8, 62u8, 127u8, 127u8,
                255u8, 255u8, 255u8, 255u8, 127u8, 127u8, 0u8, 128u8, 0u8, 0u8, 0u8, 0u8, 128u8,
                0u8, 0u8, 0u8, 0u8, 1u8, 1u8, 0u8, 0u8, 0u8, 127u8, 128u8, 0u8, 0u8, 0u8, 0u8,
                128u8, 127u8, 255u8, 128u8, 0u8, 0u8, 0u8, 0u8, 128u8, 255u8, 127u8, 192u8, 0u8,
                0u8, 0u8, 0u8, 192u8, 127u8,
            ]);
            let bytes8 = std::sync::Arc::<[u8]>::from(vec![
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                128u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 128u8,
                63u8, 240u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 240u8,
                63u8, 191u8, 248u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                248u8, 191u8, 63u8, 213u8, 85u8, 85u8, 85u8, 85u8, 85u8, 85u8, 85u8, 85u8, 85u8,
                85u8, 85u8, 85u8, 213u8, 63u8, 127u8, 239u8, 255u8, 255u8, 255u8, 255u8, 255u8,
                255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 255u8, 239u8, 127u8, 0u8, 16u8, 0u8, 0u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 16u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                0u8, 0u8, 0u8, 1u8, 1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 127u8, 240u8, 0u8, 0u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 240u8, 127u8, 255u8, 240u8, 0u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 240u8, 255u8, 127u8, 248u8,
                0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 248u8, 127u8,
            ]);
            let bytes9 = std::sync::Arc::<[u8]>::from(vec![
                65u8, 0u8, 127u8, 194u8, 128u8, 223u8, 191u8, 224u8, 160u8, 128u8, 237u8, 159u8,
                191u8, 238u8, 128u8, 128u8, 239u8, 191u8, 189u8, 239u8, 191u8, 191u8, 240u8, 144u8,
                128u8, 128u8, 244u8, 143u8, 191u8, 191u8,
            ]);
            let int32_min = (-2147483647i32).wrapping_sub(1);
            let int64_min = (-9223372036854775807i64).wrapping_sub(1);
            let two: f64 = 2.0;
            U8_S.set(Arc::new(vec![0, 1, 127, 128, 255]))
                .unwrap_or_else(|_| panic!());
            I8_S.set(Arc::new(vec![-128, -1, 0, 1, 127]))
                .unwrap_or_else(|_| panic!());
            U16_S
                .set(Arc::new(vec![0, 1, 4660, 32767, 32768, 65535]))
                .unwrap_or_else(|_| panic!());
            I16_S
                .set(Arc::new(vec![-32768, -1, 0, 1, 32767]))
                .unwrap_or_else(|_| panic!());
            I32_S
                .set(Arc::new(vec![int32_min, -1, 0, 1, 305419896, 2147483647]))
                .unwrap_or_else(|_| panic!());
            U32_S
                .set(Arc::new(vec![0, 1, 305419896, 2147483648, 4294967295]))
                .unwrap_or_else(|_| panic!());
            I64_S
                .set(Arc::new(vec![
                    int64_min,
                    -1,
                    0,
                    1,
                    81985529216486895,
                    9223372036854775807,
                ]))
                .unwrap_or_else(|_| panic!());
            F32_S
                .set(Arc::new(vec![
                    0.0,
                    -0.0,
                    1.0,
                    -1.5,
                    0.3333333333333333,
                    (two - two.powf(-23.0)) * two.powf(127.0),
                    two.powf(-126.0),
                    two.powf(-149.0),
                    f64::INFINITY,
                    -f64::INFINITY,
                    f64::NAN,
                ]))
                .unwrap_or_else(|_| panic!());
            F64_S
                .set(Arc::new(vec![
                    0.0,
                    -0.0,
                    1.0,
                    -1.5,
                    0.3333333333333333,
                    (two - two.powf(-52.0)) * two.powf(1023.0),
                    two.powf(-1022.0),
                    two.powf(-1074.0),
                    f64::INFINITY,
                    -f64::INFINITY,
                    f64::NAN,
                ]))
                .unwrap_or_else(|_| panic!());
            TEXT.set(Arc::new("A\0\u{7f}\u{80}߿ࠀ퟿�￿𐀀􏿿".to_string()))
                .unwrap_or_else(|_| panic!());
            let groups: temper_core::List<Arc<[u8]>> = Arc::new(vec![
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    {
                        let length = temper_core::ListedTrait::len(&u8_s());
                        let mut i: i32 = 0;
                        while i < length {
                            let v = temper_core::ListedTrait::get(&u8_s(), i);
                            i = i.wrapping_add(1);
                            temper_core::bytes::builder::append_u8(&b, v);
                        }
                    }
                    let length = temper_core::ListedTrait::len(&i8_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&i8_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_i8(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&u16_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&u16_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_u16_be(&b, v);
                        temper_core::bytes::builder::append_u16_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&i16_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&i16_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_i16_be(&b, v);
                        temper_core::bytes::builder::append_i16_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&i32_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&i32_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_i32_be(&b, v);
                        temper_core::bytes::builder::append_i32_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&u32_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&u32_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_u32_be(&b, v);
                        temper_core::bytes::builder::append_u32_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&i64_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&i64_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_i64_be(&b, v);
                        temper_core::bytes::builder::append_i64_le(&b, v);
                        temper_core::bytes::builder::append_i64_be(&b, v);
                        temper_core::bytes::builder::append_i64_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&f32_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&f32_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_f32_be(&b, v);
                        temper_core::bytes::builder::append_f32_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&f64_s());
                    let mut i: i32 = 0;
                    while i < length {
                        let v = temper_core::ListedTrait::get(&f64_s(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_f64_be(&b, v);
                        temper_core::bytes::builder::append_f64_le(&b, v);
                    }
                })),
                written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_utf8(&b, text());
                })),
            ]);
            {
                let length = temper_core::ListedTrait::len(&groups);
                let mut i2: i32 = 0;
                while i2 < length {
                    let g = temper_core::ListedTrait::get(&groups, i2);
                    i2 = i2.wrapping_add(1);
                    println!("{}", to_hex(g.clone()));
                }
            }
            let goldens: temper_core::List<Arc<[u8]>> = Arc::new(vec![
                bytes.clone(),
                bytes2.clone(),
                bytes3.clone(),
                bytes4.clone(),
                bytes5.clone(),
                bytes6.clone(),
                bytes7.clone(),
                bytes8.clone(),
                bytes9.clone(),
            ]);
            let mut same = true;
            {
                let mut i: i32 = 0;
                while i < temper_core::ListedTrait::len(&groups) {
                    same = same && temper_core::ListedTrait::get(&groups, i)
                        == temper_core::ListedTrait::get(&goldens, i);
                    i = i.wrapping_add(1);
                }
            }
            println!("same {same}");
            let line = Arc::new(std::sync::RwLock::new(String::new()));
            let g0 = temper_core::ListedTrait::get(&goldens, 0);
            {
                let mut at: i32 = 0;
                while at < 5 {
                    temper_core::string::builder::append(
                        &line,
                        Arc::new(format!(" {}", temper_core::bytes::get(&g0, at))),
                    );
                    at = at.wrapping_add(1);
                }
            }
            {
                let mut at2: i32 = 5;
                while at2 < 10 {
                    temper_core::string::builder::append(
                        &line,
                        Arc::new(format!(" {}", temper_core::bytes::get_i8(&g0, at2))),
                    );
                    at2 = at2.wrapping_add(1);
                }
            }
            println!("u8 i8:{}", temper_core::string::builder::to_string(&line));
            let g1 = temper_core::ListedTrait::get(&goldens, 1);
            let u16_line = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut at3: i32 = 0;
                while at3 < temper_core::bytes::len(&g1) {
                    temper_core::string::builder::append(
                        &u16_line,
                        Arc::new(format!(
                            " {}/{}",
                            temper_core::bytes::get_u16_be(&g1, at3),
                            temper_core::bytes::get_u16_le(&g1, at3.wrapping_add(2))
                        )),
                    );
                    at3 = at3.wrapping_add(4);
                }
            }
            println!("u16:{}", temper_core::string::builder::to_string(&u16_line));
            let g2 = temper_core::ListedTrait::get(&goldens, 2);
            let i16_line = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut at4: i32 = 0;
                while at4 < temper_core::bytes::len(&g2) {
                    temper_core::string::builder::append(
                        &i16_line,
                        Arc::new(format!(
                            " {}/{}",
                            temper_core::bytes::get_i16_be(&g2, at4),
                            temper_core::bytes::get_i16_le(&g2, at4.wrapping_add(2))
                        )),
                    );
                    at4 = at4.wrapping_add(4);
                }
            }
            println!("i16:{}", temper_core::string::builder::to_string(&i16_line));
            let g3 = temper_core::ListedTrait::get(&goldens, 3);
            let i32_line = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut at5: i32 = 0;
                while at5 < temper_core::bytes::len(&g3) {
                    temper_core::string::builder::append(
                        &i32_line,
                        Arc::new(format!(
                            " {}/{}",
                            temper_core::bytes::get_i32_be(&g3, at5),
                            temper_core::bytes::get_i32_le(&g3, at5.wrapping_add(4))
                        )),
                    );
                    at5 = at5.wrapping_add(8);
                }
            }
            println!("i32:{}", temper_core::string::builder::to_string(&i32_line));
            let g4 = temper_core::ListedTrait::get(&goldens, 4);
            let u32_line = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut at6: i32 = 0;
                while at6 < temper_core::bytes::len(&g4) {
                    temper_core::string::builder::append(
                        &u32_line,
                        Arc::new(format!(
                            " {}/{}",
                            temper_core::bytes::get_u32_be(&g4, at6),
                            temper_core::bytes::get_u32_le(&g4, at6.wrapping_add(4))
                        )),
                    );
                    at6 = at6.wrapping_add(8);
                }
            }
            println!("u32:{}", temper_core::string::builder::to_string(&u32_line));
            let g5 = temper_core::ListedTrait::get(&goldens, 5);
            let i64_line = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut at7: i32 = 0;
                while at7 < temper_core::bytes::len(&g5) {
                    temper_core::string::builder::append(
                        &i64_line,
                        Arc::new(format!(
                            " {}/{}/{}/{}",
                            temper_core::bytes::get_i64_be(&g5, at7),
                            temper_core::bytes::get_i64_le(&g5, at7.wrapping_add(8)),
                            temper_core::bytes::get_i64_be(&g5, at7.wrapping_add(16)),
                            temper_core::bytes::get_i64_le(&g5, at7.wrapping_add(24))
                        )),
                    );
                    at7 = at7.wrapping_add(32);
                }
            }
            println!(
                "i64 u64:{}",
                temper_core::string::builder::to_string(&i64_line)
            );
            G6.set(temper_core::ListedTrait::get(&goldens, 6))
                .unwrap_or_else(|_| panic!());
            let f32_back = written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                let mut at: i32 = 0;
                while at < temper_core::bytes::len(&g6()) {
                    temper_core::bytes::builder::append_f32_be(
                        &b,
                        temper_core::bytes::get_f32_be(&g6(), at),
                    );
                    temper_core::bytes::builder::append_f32_le(
                        &b,
                        temper_core::bytes::get_f32_le(&g6(), at.wrapping_add(4)),
                    );
                    at = at.wrapping_add(8);
                }
            }));
            G7.set(temper_core::ListedTrait::get(&goldens, 7))
                .unwrap_or_else(|_| panic!());
            let f64_back = written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                let mut at: i32 = 0;
                while at < temper_core::bytes::len(&g7()) {
                    temper_core::bytes::builder::append_f64_be(
                        &b,
                        temper_core::bytes::get_f64_be(&g7(), at),
                    );
                    temper_core::bytes::builder::append_f64_le(
                        &b,
                        temper_core::bytes::get_f64_le(&g7(), at.wrapping_add(8)),
                    );
                    at = at.wrapping_add(16);
                }
            }));
            println!(
                "f32 {} {} {} f64 {} {}",
                f32_back.clone() == g6(),
                temper_core::float64::to_string(temper_core::bytes::get_f32_be(&g6(), 16)),
                temper_core::float64::to_string(temper_core::bytes::get_f32_le(&g6(), 28)),
                f64_back.clone() == g7(),
                temper_core::float64::to_string(temper_core::bytes::get_f64_be(&g7(), 48))
            );
            let decoded = temper_core::bytes::from_utf8(&temper_core::ListedTrait::get(&goldens, 8))
                .unwrap_or_else(|_| Arc::new("invalid".to_string()));
            let codes = Arc::new(std::sync::RwLock::new(String::new()));
            {
                let mut i3: usize = 0usize;
                while temper_core::string::has_index(&decoded, i3) {
                    let c = temper_core::string::get(&decoded, i3);
                    i3 = temper_core::string::next(&decoded, i3);
                    temper_core::string::builder::append(
                        &codes,
                        Arc::new(format!(" {}", temper_core::int_to_string(c, Some(16)))),
                    );
                }
            }
            println!(
                "utf-8 {}:{}",
                decoded == text(),
                temper_core::string::builder::to_string(&codes)
            );
            let largest32 = (two - two.powf(-23.0)) * two.powf(127.0);
            EDGES
                .set(Arc::new(vec![
                    0.3333333333333333,
                    1.0 + two.powf(-24.0),
                    1.0 + 3.0 * two.powf(-24.0),
                    largest32 + two.powf(102.0),
                    largest32 + two.powf(103.0),
                    -0.0,
                    f64::INFINITY,
                    -f64::INFINITY,
                    f64::NAN,
                ]))
                .unwrap_or_else(|_| panic!());
            println!(
                "{}",
                to_hex(written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&edges());
                    let mut i: i32 = 0;
                    while i < length {
                        let x = temper_core::ListedTrait::get(&edges(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_i32_be(
                            &b,
                            temper_core::float64::to_float32_bits(x),
                        );
                    }
                })))
            );
            println!(
                "{}",
                to_hex(written(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    let length = temper_core::ListedTrait::len(&edges());
                    let mut i: i32 = 0;
                    while i < length {
                        let x = temper_core::ListedTrait::get(&edges(), i);
                        i = i.wrapping_add(1);
                        temper_core::bytes::builder::append_f64_be(
                            &b,
                            temper_core::float64::round_to_float32(x),
                        );
                    }
                })))
            );
            Ok(())
        })
        .clone()
}

pub(crate) fn to_hex(b: Arc<[u8]>) -> Arc<String> {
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

pub(crate) fn written(f: Arc<dyn Fn(Arc<std::sync::RwLock<Vec<u8>>>) + Send + Sync>) -> Arc<[u8]> {
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    f(b.clone());
    temper_core::bytes::builder::to_bytes(&b)
}

static U8_S: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn u8_s() -> temper_core::List<i32> {
    crate::support::initialized(|| U8_S.get()).clone()
}

static I8_S: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn i8_s() -> temper_core::List<i32> {
    crate::support::initialized(|| I8_S.get()).clone()
}

static U16_S: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn u16_s() -> temper_core::List<i32> {
    crate::support::initialized(|| U16_S.get()).clone()
}

static I16_S: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn i16_s() -> temper_core::List<i32> {
    crate::support::initialized(|| I16_S.get()).clone()
}

static I32_S: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn i32_s() -> temper_core::List<i32> {
    crate::support::initialized(|| I32_S.get()).clone()
}

static U32_S: OnceLock<temper_core::List<i64>> = OnceLock::new();

pub(crate) fn u32_s() -> temper_core::List<i64> {
    crate::support::initialized(|| U32_S.get()).clone()
}

static I64_S: OnceLock<temper_core::List<i64>> = OnceLock::new();

pub(crate) fn i64_s() -> temper_core::List<i64> {
    crate::support::initialized(|| I64_S.get()).clone()
}

static F32_S: OnceLock<temper_core::List<f64>> = OnceLock::new();

pub(crate) fn f32_s() -> temper_core::List<f64> {
    crate::support::initialized(|| F32_S.get()).clone()
}

static F64_S: OnceLock<temper_core::List<f64>> = OnceLock::new();

pub(crate) fn f64_s() -> temper_core::List<f64> {
    crate::support::initialized(|| F64_S.get()).clone()
}

static TEXT: OnceLock<Arc<String>> = OnceLock::new();

pub(crate) fn text() -> Arc<String> {
    crate::support::initialized(|| TEXT.get()).clone()
}

static G6: OnceLock<Arc<[u8]>> = OnceLock::new();

pub(crate) fn g6() -> Arc<[u8]> {
    crate::support::initialized(|| G6.get()).clone()
}

static G7: OnceLock<Arc<[u8]>> = OnceLock::new();

pub(crate) fn g7() -> Arc<[u8]> {
    crate::support::initialized(|| G7.get()).clone()
}

static EDGES: OnceLock<temper_core::List<f64>> = OnceLock::new();

pub(crate) fn edges() -> temper_core::List<f64> {
    crate::support::initialized(|| EDGES.get()).clone()
}

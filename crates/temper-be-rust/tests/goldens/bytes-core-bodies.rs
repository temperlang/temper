use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let bytes2 = std::sync::Arc::<[u8]>::from(vec![0u8, 255u8, 127u8]);
            let bytes3 = std::sync::Arc::<[u8]>::from(vec![202u8, 254u8]);
            let bytes4 = std::sync::Arc::<[u8]>::from(vec![
                0u8, 1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8, 8u8, 9u8, 10u8, 11u8, 12u8, 13u8, 14u8,
                15u8, 16u8, 17u8, 18u8, 19u8, 20u8, 21u8, 22u8, 23u8, 24u8, 25u8, 26u8, 27u8, 28u8,
                29u8, 30u8, 31u8, 32u8, 33u8, 34u8, 35u8, 36u8, 37u8, 38u8, 39u8, 40u8, 41u8, 42u8,
                43u8, 44u8, 45u8, 46u8, 47u8, 48u8, 49u8, 50u8, 51u8, 52u8, 53u8, 54u8, 55u8, 56u8,
                57u8, 58u8, 59u8, 60u8, 61u8, 62u8, 63u8, 64u8, 65u8, 66u8, 67u8, 68u8, 69u8, 70u8,
                71u8, 72u8, 73u8, 74u8, 75u8, 76u8, 77u8, 78u8, 79u8, 80u8, 81u8, 82u8, 83u8, 84u8,
                85u8, 86u8, 87u8, 88u8, 89u8, 90u8, 91u8, 92u8, 93u8, 94u8, 95u8, 96u8, 97u8, 98u8,
                99u8, 100u8, 101u8, 102u8, 103u8, 104u8, 105u8, 106u8, 107u8, 108u8, 109u8, 110u8,
                111u8, 112u8, 113u8, 114u8, 115u8, 116u8, 117u8, 118u8, 119u8, 120u8, 121u8, 122u8,
                123u8, 124u8, 125u8, 126u8, 127u8, 128u8, 129u8, 130u8, 131u8, 132u8, 133u8, 134u8,
                135u8, 136u8, 137u8, 138u8, 139u8, 140u8, 141u8, 142u8, 143u8, 144u8, 145u8, 146u8,
                147u8, 148u8, 149u8, 150u8, 151u8, 152u8, 153u8, 154u8, 155u8, 156u8, 157u8, 158u8,
                159u8, 160u8, 161u8, 162u8, 163u8, 164u8, 165u8, 166u8, 167u8, 168u8, 169u8, 170u8,
                171u8, 172u8, 173u8, 174u8, 175u8, 176u8, 177u8, 178u8, 179u8, 180u8, 181u8, 182u8,
                183u8, 184u8, 185u8, 186u8, 187u8, 188u8, 189u8, 190u8, 191u8, 192u8, 193u8, 194u8,
                195u8, 196u8, 197u8, 198u8, 199u8, 200u8, 201u8, 202u8, 203u8, 204u8, 205u8, 206u8,
                207u8, 208u8, 209u8, 210u8, 211u8, 212u8, 213u8, 214u8, 215u8, 216u8, 217u8, 218u8,
                219u8, 220u8, 221u8, 222u8, 223u8, 224u8, 225u8, 226u8, 227u8, 228u8, 229u8, 230u8,
                231u8, 232u8, 233u8, 234u8, 235u8, 236u8, 237u8, 238u8, 239u8, 240u8, 241u8, 242u8,
                243u8, 244u8, 245u8, 246u8, 247u8, 248u8, 249u8, 250u8, 251u8, 252u8, 253u8, 254u8,
                255u8,
            ]);
            let abc = built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                temper_core::bytes::builder::append_u8(&b, 97);
                temper_core::bytes::builder::append_u8(&b, 98);
                temper_core::bytes::builder::append_u8(&b, 99);
            }));
            let same = built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                temper_core::bytes::builder::append_utf8(&b, Arc::new("abc".to_string()));
            }));
            let joined = temper_core::bytes::concat(&Arc::new(vec![
                temper_core::bytes::slice(&abc, 0, 1),
                temper_core::bytes::slice(&abc, 1, 3),
            ]));
            println!(
                "{} {} {} {} [{}]",
                temper_core::bytes::len(&abc),
                temper_core::bytes::get(&abc, 0),
                temper_core::bytes::get(&abc, 2),
                to_hex(temper_core::bytes::slice(&abc, 1, 9)),
                to_hex(temper_core::bytes::slice(&abc, 2, 1))
            );
            println!(
                "{} {} {} {}",
                abc.clone() == same.clone(),
                abc.clone() == joined.clone(),
                abc.clone() == temper_core::bytes::slice(&abc, 0, 2),
                abc.clone() != same.clone()
            );
            let literal = bytes2.clone();
            println!(
                "{} {}",
                literal.clone()
                    == built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                        temper_core::bytes::builder::append_u8(&b, 0);
                        temper_core::bytes::builder::append_u8(&b, 255);
                        temper_core::bytes::builder::append_u8(&b, 127);
                    })),
                to_hex(bytes3.clone())
            );
            let every = bytes4.clone();
            println!(
                "{} {} {} {} {}",
                temper_core::bytes::len(&every),
                temper_core::bytes::get(&every, 0),
                temper_core::bytes::get(&every, 127),
                temper_core::bytes::get(&every, 255),
                every.clone()
                    == built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                        let mut i: i32 = 0;
                        while i < 256 {
                            temper_core::bytes::builder::append_u8(&b, i);
                            i = i.wrapping_add(1);
                        }
                    }))
            );
            let b = Arc::new(std::sync::RwLock::new(Vec::new()));
            temper_core::bytes::builder::append_u8(&b, 1);
            let first = temper_core::bytes::builder::to_bytes(&b);
            temper_core::bytes::builder::set_u8(&b, 0, 2);
            temper_core::bytes::builder::append_u16_be(&b, 0);
            temper_core::bytes::builder::append_utf8(&b, Arc::new("hi".to_string()));
            temper_core::bytes::builder::set_u16_be(
                &b,
                1,
                temper_core::bytes::builder::len(&b).wrapping_sub(3),
            );
            println!(
                "{} {}",
                to_hex(first.clone()),
                to_hex(temper_core::bytes::builder::to_bytes(&b))
            );
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_u8(&b, 0);
                    temper_core::bytes::builder::append_u8(&b, 255);
                    temper_core::bytes::builder::append_i8(&b, -128);
                    temper_core::bytes::builder::append_i8(&b, 127);
                })))
            );
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_u16_be(&b, 4660);
                    temper_core::bytes::builder::append_u16_le(&b, 4660);
                    temper_core::bytes::builder::append_u16_le(&b, 65535);
                })))
            );
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_i16_be(&b, -2);
                    temper_core::bytes::builder::append_i16_le(&b, -32768);
                    temper_core::bytes::builder::append_i16_be(&b, 32767);
                })))
            );
            INT32_MIN
                .set((-2147483647i32).wrapping_sub(1))
                .unwrap_or_else(|_| panic!());
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_i32_be(&b, int32_min());
                    temper_core::bytes::builder::append_i32_le(&b, int32_min());
                    temper_core::bytes::builder::append_i32_be(&b, 2147483647);
                })))
            );
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_u32_be(&b, 4294967295);
                    temper_core::bytes::builder::append_u32_le(&b, 16909060);
                })))
            );
            INT64_MIN
                .set((-9223372036854775807i64).wrapping_sub(1))
                .unwrap_or_else(|_| panic!());
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_i64_be(&b, int64_min());
                    temper_core::bytes::builder::append_i64_le(&b, 9223372036854775807);
                })))
            );
            println!(
                "{}",
                to_hex(built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                    temper_core::bytes::builder::append_i64_be(&b, -1);
                    temper_core::bytes::builder::append_i64_le(&b, 72623859790382856);
                })))
            );
            let w = built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                temper_core::bytes::builder::append_u8(&b, 128);
                temper_core::bytes::builder::append_u16_le(&b, 65534);
                temper_core::bytes::builder::append_u32_be(&b, 4294967295);
                temper_core::bytes::builder::append_i64_le(&b, int64_min());
                temper_core::bytes::builder::append_i64_be(&b, -1);
            }));
            println!(
                "{} {} {} {} {}",
                temper_core::bytes::get(&w, 0),
                temper_core::bytes::get_i8(&w, 0),
                temper_core::bytes::get_u16_le(&w, 1),
                temper_core::bytes::get_i16_le(&w, 1),
                temper_core::bytes::get_u16_be(&w, 1)
            );
            println!(
                "{} {} {}",
                temper_core::bytes::get_u32_be(&w, 3),
                temper_core::bytes::get_i32_be(&w, 3),
                temper_core::bytes::get_u32_le(&w, 3)
            );
            println!(
                "{} {} {} {}",
                temper_core::bytes::get_i64_le(&w, 7),
                temper_core::bytes::get_i64_be(&w, 7),
                temper_core::bytes::get_i64_be(&w, 15),
                temper_core::bytes::get_i64_le(&w, 15)
            );
            TWO.set(2.0).unwrap_or_else(|_| panic!());
            LARGEST
                .set((two() - two().powf(-23.0)) * two().powf(127.0))
                .unwrap_or_else(|_| panic!());
            let f32_s = built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                bytes_builder_append_f32_be(b.clone(), 0.3333333333333333);
                bytes_builder_append_f32_be(b.clone(), 1.0 + two().powf(-24.0));
                bytes_builder_append_f32_be(b.clone(), 1.0 + 3.0 * two().powf(-24.0));
                bytes_builder_append_f32_be(b.clone(), largest());
                bytes_builder_append_f32_be(b.clone(), largest() + two().powf(102.0));
                bytes_builder_append_f32_be(b.clone(), largest() + two().powf(103.0));
                bytes_builder_append_f32_le(b.clone(), -0.0);
                bytes_builder_append_f32_be(b.clone(), f64::INFINITY);
                bytes_builder_append_f32_be(b.clone(), -f64::INFINITY);
                bytes_builder_append_f32_be(b.clone(), f64::NAN);
            }));
            {
                let mut i: i32 = 0;
                while i < temper_core::bytes::len(&f32_s) {
                    println!(
                        "{}",
                        to_hex(temper_core::bytes::slice(&f32_s, i, i.wrapping_add(4)))
                    );
                    i = i.wrapping_add(4);
                }
            }
            println!(
                "{} {} {} {}",
                temper_core::float64::to_string(bytes_get_f32_be(f32_s.clone(), 0)),
                temper_core::float64::cmp(bytes_get_f32_be(f32_s.clone(), 12), largest()) == 0,
                temper_core::float64::to_string(bytes_get_f32_le(f32_s.clone(), 24)),
                temper_core::float64::to_string(bytes_get_f32_be(f32_s.clone(), 36))
            );
            let f64_s = built(Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
                temper_core::bytes::builder::append_f64_be(&b, 1.5);
                temper_core::bytes::builder::append_f64_le(&b, -0.0);
                temper_core::bytes::builder::append_f64_be(&b, f64::NAN);
            }));
            println!("{}", to_hex(f64_s.clone()));
            println!(
                "{} {} {}",
                temper_core::float64::to_string(temper_core::bytes::get_f64_be(&f64_s, 0)),
                temper_core::float64::to_string(temper_core::bytes::get_f64_le(&f64_s, 8)),
                temper_core::float64::to_string(temper_core::bytes::get_f64_be(&f64_s, 16))
            );
            let text = Arc::new("Aé€😀".to_string());
            let utf8 = temper_core::bytes::to_utf8(&text);
            println!(
                "{} {}",
                to_hex(utf8.clone()),
                string_from_utf8(utf8.clone()).unwrap_or_else(|_| Arc::new("invalid".to_string()))
                    == text
            );
            {
                let list: temper_core::List<temper_core::List<i32>> = Arc::new(vec![
                    Arc::new(vec![192, 175]),
                    Arc::new(vec![237, 160, 128]),
                    Arc::new(vec![244, 144, 128, 128]),
                    Arc::new(vec![226, 130]),
                ]);
                let length = temper_core::ListedTrait::len(&list);
                let mut i2: i32 = 0;
                while i2 < length {
                    let input: temper_core::List<i32> = temper_core::ListedTrait::get(&list, i2);
                    i2 = i2.wrapping_add(1);
                    let bytes = bad(input.clone());
                    println!(
                        "{}: {}{}",
                        to_hex(bytes.clone()),
                        string_from_utf8(bytes.clone())
                            .unwrap_or_else(|_| Arc::new("invalid".to_string())),
                        codes(string_from_utf8_lossy(bytes.clone()))
                    );
                }
            }
            let lossy = string_from_utf8_lossy(bad(Arc::new(vec![
                225, 128, 226, 240, 145, 146, 241, 191, 65,
            ])));
            println!("lossy:{}", codes(lossy.clone()));
            let both_bad = Arc::new(std::sync::RwLock::new(Vec::new()));
            temper_core::bytes::builder::append_u8(&both_bad, 0);
            temper_core::bytes::builder::set_u8(&both_bad, 5, 300);
            Ok(())
        })
        .clone()
}

pub(crate) fn float64_to_float32_bits(float64: f64) -> i32 {
    if temper_core::float64::cmp(float64, f64::NAN) == 0 {
        return 2143289344;
    }
    let mut sign: i32 = 0;
    let mut a = float64;
    if temper_core::float64::cmp(a, 0.0) < 0 {
        sign = (-2147483647i32).wrapping_sub(1);
        a = -a;
    }
    let p1: f64 = 2.0;
    let p2 = p1 * p1;
    let p4 = p2 * p2;
    let p8 = p4 * p4;
    let p16 = p8 * p8;
    let p32 = p16 * p16;
    let p64 = p32 * p32;
    let p128 = p64 * p64;
    if temper_core::float64::cmp(a, p128) >= 0 {
        return sign | 2139095040;
    }
    let whole = p32 * p16 * p4;
    if temper_core::float64::cmp(a * p128, p2) < 0 {
        let units = a * p128 * p16 * p4 * p1;
        return sign | (units + whole - whole) as i32;
    }
    let h1: f64 = 0.5;
    let h2 = h1 * h1;
    let h4 = h2 * h2;
    let h8 = h4 * h4;
    let h16 = h8 * h8;
    let h32 = h16 * h16;
    let h64 = h32 * h32;
    let h128 = h64 * h64;
    let mut m = a * p128 * h2;
    let mut exponent = -126.0;
    if temper_core::float64::cmp(m, p128) >= 0 {
        m *= h128;
        exponent += 128.0;
    }
    if temper_core::float64::cmp(m, p64) >= 0 {
        m *= h64;
        exponent += 64.0;
    }
    if temper_core::float64::cmp(m, p32) >= 0 {
        m *= h32;
        exponent += 32.0;
    }
    if temper_core::float64::cmp(m, p16) >= 0 {
        m *= h16;
        exponent += 16.0;
    }
    if temper_core::float64::cmp(m, p8) >= 0 {
        m *= h8;
        exponent += 8.0;
    }
    if temper_core::float64::cmp(m, p4) >= 0 {
        m *= h4;
        exponent += 4.0;
    }
    if temper_core::float64::cmp(m, p2) >= 0 {
        m *= h2;
        exponent += 2.0;
    }
    if temper_core::float64::cmp(m, p1) >= 0 {
        m *= h1;
        exponent += 1.0;
    }
    let unit = p16 * p4 * p2 * p1;
    let significand = m * unit + whole - whole;
    sign | ((exponent + 126.0) * unit + significand) as i32
}

pub(crate) fn bytes_builder_append_f32_be(
    bytes_builder: Arc<std::sync::RwLock<Vec<u8>>>,
    value: f64,
) {
    temper_core::bytes::builder::append_i32_be(&bytes_builder, float64_to_float32_bits(value));
}

pub(crate) fn bytes_builder_append_f32_le(
    bytes_builder: Arc<std::sync::RwLock<Vec<u8>>>,
    value: f64,
) {
    temper_core::bytes::builder::append_i32_le(&bytes_builder, float64_to_float32_bits(value));
}

pub(crate) fn float64_from_float32_bits(bits: i32) -> f64 {
    let exponent = bits.wrapping_shr(23) & 255;
    let fraction = (bits & 8388607) as f64;
    let mut magnitude = f64::INFINITY;
    if exponent == 255 && temper_core::float64::cmp(fraction, 0.0) != 0 {
        return f64::NAN;
    }
    if exponent != 255 {
        let p1: f64 = 2.0;
        let p2 = p1 * p1;
        let p4 = p2 * p2;
        let p8 = p4 * p4;
        let p16 = p8 * p8;
        let p32 = p16 * p16;
        let p64 = p32 * p32;
        let p128 = p64 * p64;
        let h1: f64 = 0.5;
        let h4 = h1 * h1 * h1 * h1;
        let h16 = h4 * h4 * h4 * h4;
        let h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
        let mut scale = exponent;
        magnitude = fraction;
        if exponent != 0 {
            magnitude = fraction + p16 * p4 * p2 * p1;
            scale = scale.wrapping_sub(1);
        }
        magnitude *= h128 * h16 * h4 * h1;
        if scale >= 128 {
            magnitude *= p128;
            scale = scale.wrapping_sub(128);
        }
        if scale >= 64 {
            magnitude *= p64;
            scale = scale.wrapping_sub(64);
        }
        if scale >= 32 {
            magnitude *= p32;
            scale = scale.wrapping_sub(32);
        }
        if scale >= 16 {
            magnitude *= p16;
            scale = scale.wrapping_sub(16);
        }
        if scale >= 8 {
            magnitude *= p8;
            scale = scale.wrapping_sub(8);
        }
        if scale >= 4 {
            magnitude *= p4;
            scale = scale.wrapping_sub(4);
        }
        if scale >= 2 {
            magnitude *= p2;
            scale = scale.wrapping_sub(2);
        }
        if scale >= 1 {
            magnitude *= p1;
        }
    }
    if bits < 0 {
        -magnitude
    } else {
        magnitude
    }
}

pub(crate) fn bytes_get_f32_be(bytes: Arc<[u8]>, offset: i32) -> f64 {
    float64_from_float32_bits(temper_core::bytes::get_i32_be(&bytes, offset))
}

pub(crate) fn bytes_get_f32_le(bytes: Arc<[u8]>, offset: i32) -> f64 {
    float64_from_float32_bits(temper_core::bytes::get_i32_le(&bytes, offset))
}

pub(crate) fn utf8_sequence_length(bytes: Arc<[u8]>, at: i32) -> i32 {
    let lead = temper_core::bytes::get(&bytes, at);
    if lead < 128 {
        return 1;
    }
    let length: i32;
    let mut low: i32 = 128;
    let mut high: i32 = 191;
    if 194 <= lead && lead <= 223 {
        length = 2;
    } else if 224 <= lead && lead <= 239 {
        length = 3;
        if lead == 224 {
            low = 160;
        } else if lead == 237 {
            high = 159;
        }
    } else if 240 <= lead && lead <= 244 {
        length = 4;
        if lead == 240 {
            low = 144;
        } else if lead == 244 {
            high = 143;
        }
    } else {
        return -1;
    }
    let available = temper_core::bytes::len(&bytes).wrapping_sub(at);
    if available < 2 {
        return -1;
    }
    let second = temper_core::bytes::get(&bytes, at.wrapping_add(1));
    if second < low || second > high {
        return -1;
    }
    if length == 2 {
        return 2;
    }
    if available < 3 {
        return -2;
    }
    let third = temper_core::bytes::get(&bytes, at.wrapping_add(2));
    if third < 128 || third > 191 {
        return -2;
    }
    if length == 3 {
        return 3;
    }
    if available < 4 {
        return -3;
    }
    let fourth = temper_core::bytes::get(&bytes, at.wrapping_add(3));
    if fourth < 128 || fourth > 191 {
        return -3;
    }
    4
}

pub(crate) fn utf8_valid_until(bytes: Arc<[u8]>, begin: i32) -> i32 {
    let end = temper_core::bytes::len(&bytes);
    let mut at = begin;
    while at < end {
        if temper_core::bytes::get(&bytes, at) < 128 {
            at = at.wrapping_add(1);
        } else {
            let length = utf8_sequence_length(bytes.clone(), at);
            if length < 0 {
                return at;
            }
            at = at.wrapping_add(length);
        }
    }
    end
}

pub(crate) fn string_from_utf8(bytes: Arc<[u8]>) -> temper_core::Result<Arc<String>> {
    let end = temper_core::bytes::len(&bytes);
    if utf8_valid_until(bytes.clone(), 0) < end {
        return Err(temper_core::Error::new());
    }
    Ok(temper_core::bytes::from_valid_utf8(&bytes, 0, end))
}

pub(crate) fn string_from_utf8_lossy(bytes: Arc<[u8]>) -> Arc<String> {
    let end = temper_core::bytes::len(&bytes);
    let mut bad = utf8_valid_until(bytes.clone(), 0);
    if bad == end {
        return temper_core::bytes::from_valid_utf8(&bytes, 0, end);
    }
    let out = Arc::new(std::sync::RwLock::new(String::new()));
    let mut at: i32 = 0;
    while bad < end {
        temper_core::string::builder::append(
            &out,
            temper_core::bytes::from_valid_utf8(&bytes, at, bad),
        );
        temper_core::string::builder::append(&out, Arc::new("�".to_string()));
        at = bad.wrapping_sub(utf8_sequence_length(bytes.clone(), bad));
        bad = utf8_valid_until(bytes.clone(), at);
    }
    temper_core::string::builder::append(
        &out,
        temper_core::bytes::from_valid_utf8(&bytes, at, end),
    );
    temper_core::string::builder::to_string(&out)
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

pub(crate) fn built(f: Arc<dyn Fn(Arc<std::sync::RwLock<Vec<u8>>>) + Send + Sync>) -> Arc<[u8]> {
    let b = Arc::new(std::sync::RwLock::new(Vec::new()));
    f(b.clone());
    temper_core::bytes::builder::to_bytes(&b)
}

static INT32_MIN: OnceLock<i32> = OnceLock::new();

pub(crate) fn int32_min() -> i32 {
    *crate::support::initialized(|| INT32_MIN.get())
}

static INT64_MIN: OnceLock<i64> = OnceLock::new();

pub(crate) fn int64_min() -> i64 {
    *crate::support::initialized(|| INT64_MIN.get())
}

static TWO: OnceLock<f64> = OnceLock::new();

pub(crate) fn two() -> f64 {
    *crate::support::initialized(|| TWO.get())
}

static LARGEST: OnceLock<f64> = OnceLock::new();

pub(crate) fn largest() -> f64 {
    *crate::support::initialized(|| LARGEST.get())
}

pub(crate) fn codes(s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    let out = Arc::new(std::sync::RwLock::new(String::new()));
    {
        let mut i: usize = 0usize;
        while temper_core::string::has_index(&s, i) {
            let c = temper_core::string::get(&s, i);
            i = temper_core::string::next(&s, i);
            temper_core::string::builder::append(
                &out,
                Arc::new(format!(" {}", temper_core::int_to_string(c, Some(16)))),
            );
        }
    }
    temper_core::string::builder::to_string(&out)
}

pub(crate) fn bad(values: impl temper_core::ToList<i32>) -> Arc<[u8]> {
    let values = values.to_list();
    built({
        let values = values.clone();
        Arc::new(move |b: Arc<std::sync::RwLock<Vec<u8>>>| {
            let length = temper_core::ListedTrait::len(&values);
            let mut i: i32 = 0;
            while i < length {
                let v = temper_core::ListedTrait::get(&values, i);
                i = i.wrapping_add(1);
                temper_core::bytes::builder::append_u8(&b, v);
            }
        })
    })
}

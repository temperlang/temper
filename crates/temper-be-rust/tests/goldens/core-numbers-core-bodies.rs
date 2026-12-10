use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let one: i32 = 1;
            let big = 2147483647i32.wrapping_mul(one);
            let small = (-2147483648i32).wrapping_neg().wrapping_mul(one);
            println!(
                "{} {} {} {} {} {}",
                big.wrapping_add(1),
                small.wrapping_sub(1),
                one.wrapping_add(1),
                one.wrapping_sub(1),
                small.wrapping_add(1),
                big.wrapping_sub(1)
            );
            let one64 = one as i64;
            let big64 = 9223372036854775807i64.wrapping_mul(one64);
            let small64 = big64.wrapping_neg().wrapping_sub(one64);
            println!(
                "{} {} {}",
                big64.wrapping_add(1),
                small64.wrapping_sub(1),
                one64.wrapping_sub(1)
            );
            println!(
                "{} {} {}",
                big64.wrapping_mul(one64.wrapping_add(one64)),
                small64.wrapping_sub(one64),
                small64.wrapping_mul(small64)
            );
            let zero = one.wrapping_sub(one);
            println!(
                "{} {} {} {} {} {}",
                big.signum(),
                small.signum(),
                zero.signum(),
                one.signum(),
                zero.wrapping_sub(one).signum(),
                small.wrapping_add(1).signum()
            );
            DIGITS
                .set(Arc::new(vec![1, 2, 3]))
                .unwrap_or_else(|_| panic!());
            println!("{} {} {} {}", from(0), from(1), from(3), from(7));
            let inf = 1e308 * 10.0;
            let nan = inf - inf;
            let ninf = 0.0 - inf;
            println!(
                "{} {} {} {} {}",
                temper_core::float64::near(nan, nan, None, None),
                temper_core::float64::near(inf, inf, None, None),
                temper_core::float64::near(ninf, ninf, None, None),
                temper_core::float64::near(nan, 1.0, None, None),
                temper_core::float64::near(1.0, nan, None, None)
            );
            println!(
                "{} {} {} {} {} {}",
                temper_core::float64::near(inf, 1.0, None, None),
                temper_core::float64::near(inf, ninf, None, None),
                temper_core::float64::near(inf, 1.0, Some(0.0), Some(0.0)),
                temper_core::float64::near(inf, inf, Some(0.0), Some(0.0)),
                temper_core::float64::near(inf, 1.0, Some(1.0), Some(inf)),
                temper_core::float64::near(1.0, ninf, Some(1.0), Some(inf))
            );
            println!(
                "{} {} {} {}",
                temper_core::float64::near(1.0, 1.5, Some(nan), Some(1.0)),
                temper_core::float64::near(1.0, 1.5, Some(1.0), Some(nan)),
                temper_core::float64::near(1.0, 1.0, Some(nan), Some(nan)),
                temper_core::float64::near(-0.0, 0.0, Some(0.0), Some(0.0))
            );
            println!(
                "{} {} {} {}",
                temper_core::float64::near(1.0, 1.0 + 1e-10, None, None),
                temper_core::float64::near(1.0, 1.1, None, None),
                temper_core::float64::near(1.0, 1.1, Some(0.2), None),
                temper_core::float64::near(0.0, 1e-300, Some(1e-9), Some(1e-12))
            );
            println!(
                "{} {} {} {}",
                temper_core::float64::cmp(temper_core::float64::max(nan, 1.0), nan) == 0,
                temper_core::float64::cmp(temper_core::float64::max(1.0, nan), nan) == 0,
                temper_core::float64::cmp(temper_core::float64::min(nan, 1.0), nan) == 0,
                temper_core::float64::cmp(temper_core::float64::min(1.0, nan), nan) == 0
            );
            let bits_of: temper_core::List<f64> =
                Arc::new(vec![1.5, -0.0, 2.0f64.powf(-1074.0), inf]);
            println!(
                "{}",
                temper_core::listed::join(
                    &bits_of,
                    Arc::new(" ".to_string()),
                    &(|x: f64| bits_hex(x)),
                )
            );
            println!(
                "{}",
                temper_core::listed::join(
                    &bits_of,
                    Arc::new(" ".to_string()),
                    &(|x: f64| Arc::new(back_from_bits(x).to_string())),
                )
            );
            let read32 = float64_from_float32_bits(1051372203);
            let rounded32 = float64_round_to_float32(0.3333333333333333);
            println!("{} {}", bits_hex(read32), bits_hex(rounded32));
            println!("{}", bits_hex(nan));
            println!(
                "{}",
                temper_core::listed::reduce_from_index(
                    &digits(),
                    0,
                    -1,
                    &(|s: i32, _n: i32| s.wrapping_add(1)),
                )
            );
            Ok(())
        })
        .clone()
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

pub(crate) fn float64_round_to_float32(float64: f64) -> f64 {
    float64_from_float32_bits(float64_to_float32_bits(float64))
}

static DIGITS: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn digits() -> temper_core::List<i32> {
    crate::support::initialized(|| DIGITS.get()).clone()
}

pub(crate) fn from(index: i32) -> i32 {
    temper_core::listed::reduce_from_index(
        &digits(),
        100,
        index,
        &(|s: i32, n: i32| s.wrapping_mul(10).wrapping_add(n)),
    )
}

pub(crate) fn bits_hex(x: f64) -> Arc<String> {
    temper_core::int64_to_string(temper_core::float64::to_bits(x), Some(16))
}

pub(crate) fn back_from_bits(x: f64) -> bool {
    temper_core::float64::cmp(
        temper_core::float64::from_bits(temper_core::float64::to_bits(x)),
        x,
    ) == 0
}

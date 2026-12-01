use std::sync::{Arc, OnceLock};

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let zero = {
            let subject = positive(0);
            subject.unwrap_or(-1)
        };
        let a = {
            let subject2 = positive(1);
            subject2.unwrap_or(-1)
        };
        let e = {
            let subject3 = temper_core::string::to_int("nope", None);
            subject3.unwrap_or(-5)
        };
        let f = {
            let subject4 = temper_core::string::to_float64("x");
            subject4.unwrap_or(-6.0)
        };
        let digits = temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::Repeat::new(
            temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                Arc::new(vec![temper_std::regex::CodePart::new(temper_std::regex::CodeRange::new(
                    48,
                    57,
                ))]),
                Some(false),
            )),
            1,
            None,
            Some(false),
        ));
        let h = {
            let subject5 = {
                let subject6 = {
                    let subject7 = digits.find("none", None);
                    subject7.as_ref().map(|subject7| subject7.full())
                };
                subject6.as_ref().map(|subject6| subject6.value())
            };
            subject5
                .clone()
                .unwrap_or_else(|| Arc::new("no digits".to_string()))
        };
        println!(
            "{zero} {a} {e} {} {h}",
            temper_core::float64::cmp(f, -6.0) == 0
        );
        let k = {
            let subject8 = temper_core::string::to_int64("zz", None);
            subject8.unwrap_or(-7)
        };
        let l = {
            let subject9 = temper_core::string::to_int("99999999999", None);
            subject9.unwrap_or(-8)
        };
        let m = {
            let subject10 = temper_core::float64::to_int(1e20);
            subject10.unwrap_or(-9)
        };
        let n = {
            let subject11 = temper_core::int64_to_int32(5000000000);
            subject11.unwrap_or(-10)
        };
        let t = {
            let subject12 = {
                let subject13 = temper_std::temporal::Date::from_iso_string("2023-13-01");
                subject13.as_ref().map(|subject13| subject13.to_string())
            };
            subject12
                .clone()
                .unwrap_or_else(|| Arc::new("bad date".to_string()))
        };
        let u = if temper_std::json::parse_json("[1,").is_none() {
            Arc::new("bad json".to_string())
        } else {
            Arc::new("parsed".to_string())
        };
        println!("{k} {l} {m} {n} {t} {u}");
        println!("panicking");
        let p = explode(1);
        println!("after the panic {p}");
    });
}

pub(crate) fn positive(n: i32) -> Option<i32> {
    if n > 0 {
        return None;
    }
    Some(n)
}

pub(crate) fn explode(n: i32) -> i32 {
    if n > 0 {
        panic!();
    }
    n
}

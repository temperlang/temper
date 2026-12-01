use std::sync::{Arc, OnceLock};

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let d = date(2023, 6, 29);
        println!(
            "year    = {}\nmonth   = {}\nday     = {}\nweekday = {}",
            d.year(),
            d.month(),
            d.day(),
            d.day_of_week()
        );
        println!("ISO 8601: {}", d.to_string());
        let yonks_ago = date(12, 11, 10);
        println!("ISO 8601 yonks: {}", yonks_ago.to_string());
        println!("yonksAgo.year = {}", yonks_ago.year());
        {
            let list: temper_core::List<i32> = Arc::new(vec![1700, 1800, 1900, 2000, 2100, 2400]);
            let length = temper_core::ListedTrait::len(&list);
            let mut i: i32 = 0;
            while i < length {
                let y = temper_core::ListedTrait::get(&list, i);
                i = i.wrapping_add(1);
                println!(
                    "{y}: Jan 1 weekday {}, Mar 1 weekday {}",
                    date(y, 1, 1).day_of_week(),
                    date(y, 3, 1).day_of_week()
                );
            }
        }
        println!(
            "{} {} {} {} {} {} {} {}",
            check(2024, 2, 29),
            check(2023, 2, 29),
            check(1900, 2, 29),
            check(2023, 4, 31),
            check(2023, 13, 1),
            check(2023, 0, 1),
            check(2023, 1, 0),
            check(2023, 12, 31)
        );
        temper_std::temporal::today();
        let start = date(2010, 3, 21);
        let first_years =
            temper_std::temporal::Date::years_between(start.clone(), date(2012, 3, 20));
        println!("First years between: {first_years}");
        let second_years =
            temper_std::temporal::Date::years_between(start.clone(), date(2012, 3, 21));
        println!("Second years between: {second_years}");
        let rdc = {
            let subject = temper_std::temporal::Date::from_iso_string("1596-03-31");
            subject.clone().unwrap_or_else(|| panic!())
        };
        println!(
            "Happy birthday, René: day={}, month={}, year={}",
            rdc.day(),
            rdc.month(),
            rdc.year()
        );
    });
}

pub(crate) fn date(year: i32, month: i32, day: i32) -> temper_std::temporal::Date {
    let subject = temper_std::temporal::Date::from_ymd(year, month, day);
    if let Some(subject) = &subject {
        subject.clone()
    } else {
        panic!();
    }
}

pub(crate) fn check(year: i32, month: i32, day: i32) -> Arc<String> {
    let subject = {
        let subject = temper_std::temporal::Date::from_ymd(year, month, day);
        subject.as_ref().map(|subject| subject.to_string())
    };
    subject
        .clone()
        .unwrap_or_else(|| Arc::new("none".to_string()))
}

use std::sync::OnceLock;

#[cfg(test)]
use std::sync::Arc;

#[cfg(test)]
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

#[cfg(test)]
pub(crate) fn at(i: i32) -> i32 {
    i
}

#[cfg(test)]
pub(crate) fn built() -> temper_core::ListBuilder<i32> {
    let lb: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&lb, 1, None);
    lb.clone()
}

#[cfg(test)]
pub(crate) fn read(ls: impl temper_core::ToListed<i32>, i: i32) -> i32 {
    let ls = ls.to_listed();
    temper_core::ListedTrait::get(&*ls, at(i))
}

#[cfg(test)]
pub(crate) fn write(lb: temper_core::ListBuilder<i32>, i: i32) -> i32 {
    temper_core::listed::set(&lb, at(i), 3);
    temper_core::ListedTrait::len(&lb)
}

#[cfg(test)]
pub(crate) fn insert(lb: temper_core::ListBuilder<i32>, i: i32) -> i32 {
    temper_core::listed::add(&lb, 2, Some(at(i)));
    temper_core::ListedTrait::len(&lb)
}

#[cfg(test)]
pub(crate) fn remove_last(lb: temper_core::ListBuilder<i32>, i: i32) -> i32 {
    at(i);
    temper_core::listed::remove_last(&lb)
}

#[cfg(test)]
pub(crate) fn remove_first(d: temper_core::Queue<i32>, i: i32) -> i32 {
    at(i);
    temper_core::queue::remove_first(&d)
}

#[cfg(test)]
pub(crate) fn sum(ls: impl temper_core::ToList<i32>, i: i32) -> i32 {
    let ls = ls.to_list();
    at(i);
    temper_core::listed::reduce(&ls, &(|a: i32, b: i32| a.wrapping_add(b)))
}

#[cfg(test)]
pub(crate) fn code_at(s: impl ToArcString, i: i32) -> i32 {
    let s = s.to_arc_string();
    at(i);
    temper_core::string::get(&s, s.len())
}

#[cfg(test)]
pub(crate) fn replaced(i: i32) -> Arc<String> {
    at(i);
    temper_std::regex::RegexNodeTrait::compiled(&temper_std::regex::CodePoints::new("b")).replace(
        "abc",
        Arc::new(move |_match: temper_std::regex::Match| {
            temper_core::ListedTrait::get(&Arc::new(vec![Arc::new("x".to_string())]), i)
        }),
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn list_read() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::read(Arc::new(vec![1, 2]), 5);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn list_read_at_the_end() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let ls: temper_core::List<i32> = Arc::new(vec![1, 2]);
        let r = super::read(ls.clone(), temper_core::ListedTrait::len(&ls));
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn negative_index() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::read(super::built(), -1);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn set() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::write(super::built(), 5);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn set_at_the_end() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let r = super::write(lb.clone(), temper_core::ListedTrait::len(&lb));
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn insert() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::insert(super::built(), 5);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn insert_past_the_end() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let r = super::insert(
            lb.clone(),
            temper_core::ListedTrait::len(&lb).wrapping_add(1),
        );
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn insert_at_the_end_appends() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let n = super::insert(lb.clone(), temper_core::ListedTrait::len(&lb));
        test.assert(
            n == 2 && temper_core::ListedTrait::get(&lb, 1) == 2,
            Arc::new(move || Arc::new("didn't append".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn remove_last() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::remove_last(temper_core::listed::new_builder(), 0);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn remove_first() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::remove_first(temper_core::queue::new(), 0);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn reduce() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::sum(Arc::new(vec![]), 0);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn string_read() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::code_at("ab", 0);
        test.assert(r != -1, Arc::new(move || Arc::new("caught".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn replace_callback() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::replaced(3);
        test.assert(
            r.as_str() != "",
            Arc::new(move || Arc::new("caught".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }
}

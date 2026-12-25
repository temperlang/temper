use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let entries: temper_core::ListBuilder<Entry> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![
                    Entry::new(0, 0),
                    Entry::new(1, 1),
                    Entry::new(2, 2),
                    Entry::new(3, 0),
                    Entry::new(4, 1),
                    Entry::new(5, 2),
                    Entry::new(6, 0),
                    Entry::new(7, 1),
                    Entry::new(8, 2),
                ]));
            let sorted_entries: temper_core::List<Entry> = temper_core::listed::sorted(
                &entries,
                &(|a: Entry, b: Entry| a.0.group.wrapping_sub(b.0.group)),
            );
            println!(
                "{}",
                temper_core::listed::join(
                    &sorted_entries,
                    Arc::new("\n".to_string()),
                    &(|a: Entry| a.to_string()),
                )
            );
            println!("{}", temper_core::ListedTrait::get(&entries, 1));
            temper_core::listed::sort(
                &entries,
                &(|a: Entry, b: Entry| a.0.group.wrapping_sub(b.0.group)),
            );
            println!(
                "{}",
                temper_core::listed::join(
                    &entries,
                    Arc::new("\n".to_string()),
                    &(|a: Entry| a.to_string()),
                )
            );
            munge_ints(Arc::new(vec![2, 1]));
            munge_floats(Arc::new(vec![3.4, 1.2]));
            let first = Random::new(1172);
            let first_values: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
            {
                let mut i: i32 = 0;
                while i < 5 {
                    temper_core::listed::add(&first_values, first.next(1000), None);
                    i = i.wrapping_add(1);
                }
            }
            println!(
                "prng {}",
                temper_core::listed::join(
                    &first_values,
                    Arc::new(", ".to_string()),
                    &(|a: i32| Arc::new(a.to_string())),
                )
            );
            SHAPE_NAMES
                .set(Arc::new(vec![
                    Arc::new("descending_big".to_string()),
                    Arc::new("descending_rest".to_string()),
                    Arc::new("dups".to_string()),
                    Arc::new("equal".to_string()),
                    Arc::new("nearly".to_string()),
                    Arc::new("random".to_string()),
                    Arc::new("reversed".to_string()),
                    Arc::new("reversed_dups".to_string()),
                    Arc::new("sawtooth".to_string()),
                    Arc::new("sorted".to_string()),
                    Arc::new("sorted_tail".to_string()),
                    Arc::new("swapped".to_string()),
                ]))
                .unwrap_or_else(|_| panic!());
            let sizes: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
            {
                let mut n: i32 = 0;
                while n <= 40 {
                    temper_core::listed::add(&sizes, n, None);
                    n = n.wrapping_add(1);
                }
            }
            temper_core::listed::add_all(
                &sizes,
                temper_core::Listed::new(Arc::new(vec![63, 64, 65, 100, 257, 1000, 3001])),
                None,
            );
            RANDOM.set(Random::new(1172)).unwrap_or_else(|_| panic!());
            {
                let length = temper_core::ListedTrait::len(&shape_names());
                let mut i2: i32 = 0;
                while i2 < length {
                    let name = temper_core::ListedTrait::get(&shape_names(), i2);
                    i2 = i2.wrapping_add(1);
                    let mut passed: i32 = 0;
                    {
                        let list: temper_core::List<i32> =
                            temper_core::ListedTrait::to_list(&sizes);
                        let length2 = temper_core::ListedTrait::len(&list);
                        let mut i3: i32 = 0;
                        while i3 < length2 {
                            let n2 = temper_core::ListedTrait::get(&list, i3);
                            i3 = i3.wrapping_add(1);
                            let ok = check_sorts(
                                Arc::new(format!("{name} {n2}")),
                                shape_items(name.clone(), n2, random()),
                                Arc::new(move |a: Item, b: Item| a.0.key.wrapping_sub(b.0.key)),
                            );
                            if ok {
                                passed = passed.wrapping_add(1);
                            }
                        }
                    }
                    println!("{name}: {passed} sizes ok");
                }
            }
            by_sign(
                "Int difference * 1",
                Arc::new(move |a: Item, b: Item| a.0.key.wrapping_sub(b.0.key)),
            );
            by_sign("Int difference * 1000000", Arc::new(millions_apart));
            by_sign(
                "Float64 difference * 0.25",
                Arc::new(move |a: Item, b: Item| {
                    temper_core::float64::sign((a.0.key as f64 - b.0.key as f64) * 0.25) as i32
                }),
            );
            println!("prng ends at {}", random().state());
            Ok(())
        })
        .clone()
}

struct EntryStruct {
    id: i32,
    group: i32,
}

#[derive(Clone)]
pub(crate) struct Entry(Arc<EntryStruct>);

impl Entry {
    pub fn new(id: i32, group: i32) -> Entry {
        Entry(Arc::new(EntryStruct { id, group }))
    }

    pub fn to_string(&self) -> Arc<String> {
        Arc::new(format!("{{ id: {}, group: {} }}", self.0.id, self.0.group))
    }
}

impl std::fmt::Display for Entry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

temper_core::impl_any_value_trait!(Entry, []);

pub(crate) fn munge_ints(ints: impl temper_core::ToList<i32>) {
    let ints = ints.to_list();
    let builder: temper_core::ListBuilder<i32> = temper_core::ListedTrait::to_list_builder(&ints);
    temper_core::listed::sort(&builder, &(|a: i32, b: i32| a.wrapping_sub(b)));
    println!(
        "{}",
        temper_core::listed::join(
            &temper_core::listed::sorted(&ints, &(|a: i32, b: i32| a.wrapping_sub(b))),
            Arc::new(", ".to_string()),
            &(|a: i32| Arc::new(a.to_string())),
        )
    );
    println!(
        "{}",
        temper_core::listed::join(
            &builder,
            Arc::new(", ".to_string()),
            &(|a: i32| Arc::new(a.to_string())),
        )
    );
}

pub(crate) fn munge_floats(floats: impl temper_core::ToList<f64>) {
    let floats = floats.to_list();
    let builder: temper_core::ListBuilder<f64> = temper_core::ListedTrait::to_list_builder(&floats);
    let compare_floats = Arc::new(move |a: f64, b: f64| temper_core::float64::sign(a - b) as i32);
    temper_core::listed::sort(&builder, &*compare_floats);
    println!(
        "{}",
        temper_core::listed::join(
            &temper_core::listed::sorted(&floats, &*compare_floats),
            Arc::new(", ".to_string()),
            &(|a: f64| temper_core::float64::to_string(a)),
        )
    );
    println!(
        "{}",
        temper_core::listed::join(
            &builder,
            Arc::new(", ".to_string()),
            &(|a: f64| temper_core::float64::to_string(a)),
        )
    );
}

struct ItemStruct {
    key: i32,
    index: i32,
}

#[derive(Clone)]
pub(crate) struct Item(Arc<ItemStruct>);

impl Item {
    pub fn new(key: i32, index: i32) -> Item {
        Item(Arc::new(ItemStruct { key, index }))
    }
}

temper_core::impl_any_value_trait!(Item, []);

struct RandomStruct {
    seed: RwLock<i64>,
}

#[derive(Clone)]
pub(crate) struct Random(Arc<RandomStruct>);

impl Random {
    pub fn new(seed: i64) -> Random {
        Random(Arc::new(RandomStruct {
            seed: RwLock::new(seed),
        }))
    }

    pub fn next(&self, limit: i32) -> i32 {
        {
            let mut seed = self.0.seed.write().unwrap();
            *seed = (*seed).wrapping_mul(16807).wrapping_rem(2147483647);
        }
        let value = temper_core::int64_rem(self.seed(), limit as i64).unwrap_or_else(|_| panic!());
        value as i32
    }

    pub fn state(&self) -> i64 {
        self.seed()
    }

    fn seed(&self) -> i64 {
        *self.0.seed.read().unwrap()
    }
}

temper_core::impl_any_value_trait!(Random, []);

static SHAPE_NAMES: OnceLock<temper_core::List<Arc<String>>> = OnceLock::new();

pub(crate) fn shape_names() -> temper_core::List<Arc<String>> {
    crate::support::initialized(|| SHAPE_NAMES.get()).clone()
}

pub(crate) fn shape_key(name: impl ToArcString, n: i32, i: i32, random: Random) -> i32 {
    let name = name.to_arc_string();
    if name.as_str() == "descending_big" {
        if i == n.wrapping_sub(1) {
            n
        } else {
            n.wrapping_sub(1).wrapping_sub(i)
        }
    } else if name.as_str() == "descending_rest" {
        if i < 2i32.wrapping_mul(n).wrapping_div(3) {
            n.wrapping_sub(1).wrapping_sub(i)
        } else {
            random.next(n.wrapping_add(1))
        }
    } else if name.as_str() == "dups" {
        random.next(4)
    } else if name.as_str() == "equal" {
        7
    } else if name.as_str() == "nearly" {
        if n > 1 && i == n.wrapping_sub(1) {
            0
        } else {
            i.wrapping_add(1)
        }
    } else if name.as_str() == "random" {
        random.next(n.wrapping_add(1))
    } else if name.as_str() == "reversed" {
        n.wrapping_sub(1).wrapping_sub(i)
    } else if name.as_str() == "reversed_dups" {
        n.wrapping_sub(1).wrapping_sub(i).wrapping_div(3)
    } else if name.as_str() == "sawtooth" {
        i.wrapping_add(1).wrapping_rem(5)
    } else if name.as_str() == "sorted" {
        i.wrapping_add(1)
    } else if name.as_str() == "sorted_tail" {
        if i >= n.wrapping_sub(3) {
            random.next(n.wrapping_add(1))
        } else {
            i.wrapping_add(1)
        }
    } else if name.as_str() == "swapped" {
        if i == n.wrapping_div(2).wrapping_sub(1) {
            i.wrapping_add(2)
        } else if i == n.wrapping_div(2) && i > 0 {
            i
        } else {
            i.wrapping_add(1)
        }
    } else {
        panic!()
    }
}

pub(crate) fn shape_items(
    name: impl ToArcString,
    n: i32,
    random: Random,
) -> temper_core::List<Item> {
    let name = name.to_arc_string();
    let items: temper_core::ListBuilder<Item> = temper_core::listed::new_builder();
    {
        let mut i: i32 = 0;
        while i < n {
            temper_core::listed::add(
                &items,
                Item::new(shape_key(name.clone(), n, i, random.clone()), i),
                None,
            );
            i = i.wrapping_add(1);
        }
    }
    temper_core::ListedTrait::to_list(&items)
}

pub(crate) fn reference(items: impl temper_core::ToList<Item>) -> temper_core::List<Item> {
    let items = items.to_list();
    let mut most: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&items);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&items, i);
            i = i.wrapping_add(1);
            most = most.max(item.0.key);
        }
    }
    let starts: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    {
        let mut k: i32 = 0;
        while k <= most.wrapping_add(1) {
            temper_core::listed::add(&starts, 0, None);
            k = k.wrapping_add(1);
        }
    }
    {
        let length = temper_core::ListedTrait::len(&items);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&items, i);
            i = i.wrapping_add(1);
            temper_core::listed::set(
                &starts,
                item.0.key.wrapping_add(1),
                temper_core::ListedTrait::get(&starts, item.0.key.wrapping_add(1)).wrapping_add(1),
            );
        }
    }
    {
        let mut k: i32 = 1;
        while k <= most.wrapping_add(1) {
            temper_core::listed::set(
                &starts,
                k,
                temper_core::ListedTrait::get(&starts, k)
                    .wrapping_add(temper_core::ListedTrait::get(&starts, k.wrapping_sub(1))),
            );
            k = k.wrapping_add(1);
        }
    }
    let out: temper_core::ListBuilder<Item> = temper_core::ListedTrait::to_list_builder(&items);
    {
        let length = temper_core::ListedTrait::len(&items);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&items, i);
            i = i.wrapping_add(1);
            temper_core::listed::set(
                &out,
                temper_core::ListedTrait::get(&starts, item.0.key),
                item.clone(),
            );
            temper_core::listed::set(
                &starts,
                item.0.key,
                temper_core::ListedTrait::get(&starts, item.0.key).wrapping_add(1),
            );
        }
    }
    temper_core::ListedTrait::to_list(&out)
}

pub(crate) fn same_order(
    got: impl temper_core::ToListed<Item>,
    want: impl temper_core::ToListed<Item>,
) -> bool {
    let got = got.to_listed();
    let want = want.to_listed();
    if temper_core::ListedTrait::len(&*got) != temper_core::ListedTrait::len(&*want) {
        return false;
    }
    {
        let mut i: i32 = 0;
        while i < temper_core::ListedTrait::len(&*want) {
            if temper_core::ListedTrait::get(&*got, i).0.index
                != temper_core::ListedTrait::get(&*want, i).0.index
            {
                return false;
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

pub(crate) fn check_sorts(
    what: impl ToArcString,
    items: impl temper_core::ToList<Item>,
    compare: Arc<dyn Fn(Item, Item) -> i32 + Send + Sync>,
) -> bool {
    let what = what.to_arc_string();
    let items = items.to_list();
    let want: temper_core::List<Item> = reference(items.clone());
    let builder: temper_core::ListBuilder<Item> = temper_core::ListedTrait::to_list_builder(&items);
    let mut ok = true;
    if !same_order(temper_core::listed::sorted(&items, &*compare), want.clone()) {
        println!("{what}: List sorted differs");
        ok = false;
    }
    if !same_order(
        temper_core::listed::sorted(&builder, &*compare),
        want.clone(),
    ) {
        println!("{what}: ListBuilder sorted differs");
        ok = false;
    }
    if !same_order(builder.clone(), items.clone()) {
        println!("{what}: sorted changed its input");
        ok = false;
    }
    temper_core::listed::sort(&builder, &*compare);
    if !same_order(builder.clone(), want.clone()) {
        println!("{what}: ListBuilder sort differs");
        ok = false;
    }
    ok
}

static RANDOM: OnceLock<Random> = OnceLock::new();

pub(crate) fn random() -> Random {
    crate::support::initialized(|| RANDOM.get()).clone()
}

pub(crate) fn by_sign(
    label: impl ToArcString,
    compare: Arc<dyn Fn(Item, Item) -> i32 + Send + Sync>,
) {
    let label = label.to_arc_string();
    let mut ok = true;
    {
        let length = temper_core::ListedTrait::len(&shape_names());
        let mut i: i32 = 0;
        while i < length {
            let name = temper_core::ListedTrait::get(&shape_names(), i);
            i = i.wrapping_add(1);
            {
                let list: temper_core::List<i32> = Arc::new(vec![2, 13, 100, 1000]);
                let length2 = temper_core::ListedTrait::len(&list);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let n = temper_core::ListedTrait::get(&list, i2);
                    i2 = i2.wrapping_add(1);
                    if !check_sorts(
                        Arc::new(format!("{name} {n} by {label}")),
                        shape_items(name.clone(), n, random()),
                        compare.clone(),
                    ) {
                        ok = false;
                    }
                }
            }
        }
    }
    if ok {
        println!("by {label} ok");
    }
}

pub(crate) fn millions_apart(a: Item, b: Item) -> i32 {
    a.0.key.wrapping_sub(b.0.key).wrapping_mul(1000000)
}

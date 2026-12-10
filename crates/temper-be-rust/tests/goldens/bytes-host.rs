use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let bytes = std::sync::Arc::<[u8]>::from(vec![1u8, 2u8]);
            *KEPT.write().unwrap() = Some(temper_core::bytes::builder::to_bytes(&Arc::new(
                std::sync::RwLock::new(Vec::new()),
            )));
            *KEPT_LIST.write().unwrap() = Some(Arc::new(vec![]));
            keep(bytes.clone());
            let r#box = Box::new(held());
            println!(
                "{} {} {}",
                held_hex(),
                r#box.hex(),
                temper_core::bytes::len(&{
                    let subject = held_if(true);
                    subject.clone().unwrap_or_else(|| r#box.bytes())
                })
            );
            println!("{}", counted(1));
            println!("{}", thrown());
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

static KEPT: RwLock<Option<Arc<[u8]>>> = RwLock::new(None);

pub(crate) fn kept() -> Arc<[u8]> {
    crate::support::initialized(|| KEPT.read().unwrap().clone())
}

pub fn keep(data: Arc<[u8]>) {
    crate::support::initialized(|| Some(()));
    *KEPT.write().unwrap() = Some(data.clone());
}

pub fn keep_maybe(data: Option<Arc<[u8]>>) {
    if let Some(data) = &data {
        crate::support::initialized(|| Some(()));
        *KEPT.write().unwrap() = Some(data.clone());
    }
}

pub fn held() -> Arc<[u8]> {
    kept()
}

pub fn held_if(present: bool) -> Option<Arc<[u8]>> {
    if present {
        Some(kept())
    } else {
        None
    }
}

pub fn held_hex() -> Arc<String> {
    to_hex(kept())
}

struct BoxStruct {
    stored: Arc<[u8]>,
}

#[derive(Clone)]
pub struct Box(Arc<BoxStruct>);

impl Box {
    pub fn new(data: Arc<[u8]>) -> Box {
        Box(Arc::new(BoxStruct { stored: data }))
    }

    pub fn bytes(&self) -> Arc<[u8]> {
        self.0.stored.clone()
    }

    pub fn hex(&self) -> Arc<String> {
        to_hex(self.0.stored.clone())
    }
}

temper_core::impl_any_value_trait!(Box, []);

pub fn same(data: Arc<[u8]>) -> Arc<[u8]> {
    data.clone()
}

pub fn decoded(data: Arc<[u8]>) -> Arc<String> {
    let strict =
        temper_core::bytes::from_utf8(&data).unwrap_or_else(|_| Arc::new("invalid".to_string()));
    Arc::new(format!(
        "{strict} {}",
        temper_core::bytes::from_utf8_lossy(&data)
    ))
}

static KEPT_LIST: RwLock<Option<temper_core::List<Arc<[u8]>>>> = RwLock::new(None);

pub(crate) fn kept_list() -> temper_core::List<Arc<[u8]>> {
    crate::support::initialized(|| KEPT_LIST.read().unwrap().clone())
}

pub fn keep_all(parts: impl temper_core::ToList<Arc<[u8]>>) {
    let parts = parts.to_list();
    crate::support::initialized(|| Some(()));
    *KEPT_LIST.write().unwrap() = Some(parts.clone());
}

pub fn kept_all_hex() -> Arc<String> {
    temper_core::listed::join(
        &kept_list(),
        Arc::new(",".to_string()),
        &(|b: Arc<[u8]>| to_hex(b.clone())),
    )
}

struct PacketStruct {
    payload: Arc<[u8]>,
}

#[derive(Clone)]
pub struct Packet(Arc<PacketStruct>);

impl Packet {
    pub fn new(payload: Arc<[u8]>) -> Packet {
        Packet(Arc::new(PacketStruct { payload }))
    }

    pub fn payload(&self) -> Arc<[u8]> {
        self.0.payload.clone()
    }
}

temper_core::impl_any_value_trait!(Packet, []);

pub trait SinkTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Sink;

    fn take(&self, data: Arc<[u8]>);
}

#[derive(Clone)]
pub struct Sink(Arc<dyn SinkTrait>);

impl Sink {
    pub fn new(selfish: impl SinkTrait + 'static) -> Sink {
        Sink(Arc::new(selfish))
    }
}

impl SinkTrait for Sink {
    fn clone_boxed(&self) -> Sink {
        SinkTrait::clone_boxed(&*self.0)
    }

    fn take(&self, data: Arc<[u8]>) {
        SinkTrait::take(&*self.0, data)
    }
}

temper_core::impl_any_value_trait_for_interface!(Sink);

impl std::ops::Deref for Sink {
    type Target = dyn SinkTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub fn feed(sink: Sink) {
    sink.take(kept());
}

pub(crate) fn counted(one: i32) -> i32 {
    let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let next = {
        let n = n.clone();
        Arc::new(move || {
            *n.write().unwrap() = temper_core::read_locked(&n).wrapping_add(1);
            temper_core::read_locked(&n)
        })
    };
    temper_core::read_locked(&n).wrapping_add(temper_core::int_div(next(), one).unwrap_or(0))
}

pub(crate) fn thrown() -> i32 {
    let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let next: Arc<dyn Fn() -> temper_core::Result<i32> + Send + Sync> = {
        let n = n.clone();
        Arc::new(move || {
            *n.write().unwrap() = temper_core::read_locked(&n).wrapping_add(1);
            Ok(temper_core::read_locked(&n))
        })
    };
    temper_core::read_locked(&n).wrapping_add(next().unwrap_or(0))
}

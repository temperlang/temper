use super::{i32_to_usize, into_ok, List, Listed, MissingKey, ToList};
use indexmap::IndexMap;
use std::{
    hash::Hash,
    sync::{Arc, RwLock},
};

// `len` is Temper's `length`; an `is_empty` would be API Temper lacks.
#[allow(clippy::len_without_is_empty)]
pub trait MappedTrait<K, V>: Sync + Send
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    fn for_each(&self, action: &dyn Fn(K, V));

    // TODO Receive &K? And more references all throughout be-rust?
    // TODO &Q where K: Borrow<Q>? See also indexmap::Equivalent.
    /// The key's value, or a `MissingKey` failure.
    fn get(&self, key: K) -> std::result::Result<V, MissingKey>;

    fn get_or(&self, key: K, fallback: V) -> V;

    /// The key's value, or `None`: `getOr` with a null fallback where the
    /// values aren't nullable.
    fn get_or_null(&self, key: K) -> Option<V>;

    fn has(&self, key: K) -> bool;

    fn keys(&self) -> Listed<K>;

    fn len(&self) -> i32;

    fn to_list(&self) -> List<(K, V)>;

    fn to_map(&self) -> Map<K, V>;

    fn to_map_builder(&self) -> MapBuilder<K, V>;

    fn values(&self) -> Listed<V>;
}

// Core's members that call back, as free functions, as [`MappedTrait`]'s
// methods can't be generic over the failure type and stay callable on
// its trait objects. Each plain form is its `try_` form whose callback
// can't fail (`Infallible`), which compiles away. Each `try_` form takes
// a callback that may fail (RFC 164's failure parameters) and stops at
// its first failure. Both walk a copy of the entries.

pub fn for_each<K, V>(mapped: &dyn MappedTrait<K, V>, action: &dyn Fn(K, V))
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    into_ok(try_for_each(mapped, &|k, v| {
        action(k, v);
        Ok(())
    }))
}

pub fn to_list_with<K, V, T>(mapped: &dyn MappedTrait<K, V>, action: &dyn Fn(K, V) -> T) -> List<T>
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    into_ok(try_to_list_with(mapped, &|k, v| Ok(action(k, v))))
}

pub fn try_for_each<K, V, E>(
    mapped: &dyn MappedTrait<K, V>,
    action: &dyn Fn(K, V) -> Result<(), E>,
) -> Result<(), E>
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    for (key, value) in mapped.to_list().iter().cloned() {
        action(key, value)?;
    }
    Ok(())
}

pub fn try_to_list_with<K, V, T, E>(
    mapped: &dyn MappedTrait<K, V>,
    action: &dyn Fn(K, V) -> Result<T, E>,
) -> Result<List<T>, E>
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    let mut result = vec![];
    for (key, value) in mapped.to_list().iter().cloned() {
        result.push(action(key, value)?);
    }
    Ok(result.to_list())
}

#[derive(Clone)]
pub struct Mapped<K, V>(Arc<dyn MappedTrait<K, V>>);

impl<K, V> Mapped<K, V>
where
    K: Clone + Sync + Send + Eq + Hash,
    V: Clone + Sync + Send,
{
    pub fn new(selfish: impl MappedTrait<K, V> + 'static) -> Mapped<K, V> {
        Mapped(Arc::new(selfish))
    }
}

impl<K, V> std::ops::Deref for Mapped<K, V> {
    type Target = dyn MappedTrait<K, V>;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[derive(Clone)]
pub struct Map<K, V>(Arc<IndexMap<K, V>>);

impl<K, V> Map<K, V>
where
    K: Clone + Eq + Hash,
    V: Clone,
{
    pub fn new(entries: impl ToList<(K, V)>) -> Map<K, V> {
        let entries = entries.to_list();
        let mut internal = IndexMap::with_capacity(entries.len());
        // TODO If we can implement IntoIterator for Listed, this might be nicer.
        for i in 0..entries.len() {
            let (key, value) = entries.get(i).unwrap();
            internal.insert(key.clone(), value.clone());
        }
        Map(Arc::new(internal))
    }
}

impl<K, V> MappedTrait<K, V> for Map<K, V>
where
    K: 'static + Clone + Sync + Send + Eq + Hash,
    V: 'static + Clone + Sync + Send,
{
    fn for_each(&self, action: &dyn Fn(K, V)) {
        for (key, value) in self.0.iter() {
            action(key.clone(), value.clone());
        }
    }

    fn get(&self, key: K) -> std::result::Result<V, MissingKey> {
        self.0.get(&key).cloned().ok_or_else(MissingKey::new)
    }

    fn get_or(&self, key: K, fallback: V) -> V {
        self.0.get(&key).cloned().unwrap_or(fallback)
    }

    fn get_or_null(&self, key: K) -> Option<V> {
        self.0.get(&key).cloned()
    }

    fn has(&self, key: K) -> bool {
        self.0.contains_key(&key)
    }

    fn keys(&self) -> Listed<K> {
        Listed::new(self.0.keys().cloned().collect::<Vec<_>>().to_list())
    }

    fn len(&self) -> i32 {
        self.0.len().try_into().unwrap()
    }

    fn to_list(&self) -> List<(K, V)> {
        self.0
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Vec<_>>()
            .to_list()
    }

    fn to_map(&self) -> Map<K, V> {
        self.clone()
    }

    fn to_map_builder(&self) -> MapBuilder<K, V> {
        MapBuilder(RwLock::new((*self.0).clone()).into())
    }

    fn values(&self) -> Listed<V> {
        Listed::new(self.0.values().cloned().collect::<Vec<_>>().to_list())
    }
}

#[derive(Clone)]
pub struct MapBuilder<K, V>(Arc<RwLock<IndexMap<K, V>>>);

impl<K, V> Default for MapBuilder<K, V>
where
    K: Clone + Eq + Hash,
    V: Clone,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<K, V> MapBuilder<K, V>
where
    K: Clone + Eq + Hash,
    V: Clone,
{
    pub fn new() -> MapBuilder<K, V> {
        MapBuilder(RwLock::new(IndexMap::new()).into())
    }

    pub fn clear(&self) {
        self.0.write().unwrap().clear();
    }

    // Not public!
    fn get_index(&self, index: i32) -> Option<(K, V)> {
        let index = i32_to_usize(index).unwrap();
        let internal = self.0.read().unwrap();
        let (key, value) = internal.get_index(index)?;
        Some(((*key).clone(), (*value).clone()))
    }

    /// Removes the key's entry, giving its value, or a `MissingKey` if
    /// there's none.
    pub fn remove(&self, key: K) -> std::result::Result<V, MissingKey>
    where
        K: Send + Sync + 'static,
    {
        let removed = self.0.write().unwrap().shift_remove(&key);
        removed.ok_or_else(MissingKey::new)
    }

    pub fn set(&self, key: K, value: V) {
        self.0.write().unwrap().insert(key, value);
    }
}

impl<K, V> MappedTrait<K, V> for MapBuilder<K, V>
where
    K: 'static + Clone + Sync + Send + Eq + Hash,
    V: 'static + Clone + Sync + Send,
{
    fn for_each(&self, action: &dyn Fn(K, V)) {
        for index in 0..self.len() {
            let Some((key, value)) = self.get_index(index) else {
                // Only if host code changes the builder while walking it:
                // Temper code walks only a `Map`.
                return;
            };
            action(key, value);
        }
    }

    fn get(&self, key: K) -> std::result::Result<V, MissingKey> {
        self.get_or_null(key.clone()).ok_or_else(MissingKey::new)
    }

    fn get_or(&self, key: K, fallback: V) -> V {
        self.get_or_null(key).unwrap_or(fallback)
    }

    fn get_or_null(&self, key: K) -> Option<V> {
        self.0.read().unwrap().get(&key).cloned()
    }

    fn has(&self, key: K) -> bool {
        self.0.read().unwrap().contains_key(&key)
    }

    fn keys(&self) -> Listed<K> {
        Listed::new(
            self.0
                .read()
                .unwrap()
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .to_list(),
        )
    }

    fn len(&self) -> i32 {
        self.0.read().unwrap().len().try_into().unwrap()
    }

    fn to_list(&self) -> List<(K, V)> {
        self.0
            .read()
            .unwrap()
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Vec<_>>()
            .to_list()
    }

    fn to_map(&self) -> Map<K, V> {
        Map(self.0.read().unwrap().clone().into())
    }

    fn to_map_builder(&self) -> MapBuilder<K, V> {
        MapBuilder(RwLock::new(self.0.read().unwrap().clone()).into())
    }

    fn values(&self) -> Listed<V> {
        Listed::new(
            self.0
                .read()
                .unwrap()
                .values()
                .cloned()
                .collect::<Vec<_>>()
                .to_list(),
        )
    }
}

pub trait Pair<K, V>
where
    K: Clone,
    V: Clone,
{
    fn key(&self) -> K;
    fn value(&self) -> V;
}

impl<K, V> Pair<K, V> for (K, V)
where
    K: Clone,
    V: Clone,
{
    fn key(&self) -> K {
        self.0.clone()
    }

    fn value(&self) -> V {
        self.1.clone()
    }
}

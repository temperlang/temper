# Maps

Key-value collections: `Pair`, the read-only view `Mapped`, the read-only
`Map`, and the read-write `MapBuilder`.

## Pair

*Pair* holds a *key* and its *value*, as a map's entries do.

    @connected
    export class Pair<K, V> {
      public key: K;
      public value: V;

      @connected
      public constructor(key: K, value: V) {
        this.key = key;
        this.value = value;
      }
    }

## Mapped

*Mapped* is a read-only view to key-value mapped data, such as a `Map` or
`MapBuilder`.

    @connected
    export sealed interface Mapped<K extends MapKey<K>, V> {
      /**
       * The number of key value pairs in the [snippet/type/Mapped].
       */
      @connected
      public get length(): Int {
        toList().length
      }

      /**
       * Get the value associated with [key], or throw a
       * [snippet/type/MissingKey] if there's none.
       */
      @connected
      public get(key: K): V throws MissingKey {
        let entries = toList();
        for (var i = 0; i < entries.length; i += 1) {
          let entry = entries[i];
          if (key == entry.key) {
            return entry.value;
          }
        }
        throw new MissingKey()
      }

      /**
       * Get the value associated with [key], falling back to [fallback] when no
       * such key exists. With a nullable fallback, as `null`, the result is
       * nullable too: `m.getOr(key, null)` is a `V?`.
       */
      @connected
      public getOr(key: K, fallback: V): V {
        return this[key] orelse fallback;
      }

      /**
       * Checks whether [key] is present in the [snippet/type/Mapped].
       */
      @connected
      public has(key: K): Boolean {
        return do { this[key]; true } orelse false;
      }

      /**
       * Gets a [snippet/type/Listed] of all of the keys.
       */
      @connected
      public keys(): Listed<K> {
        listedMap(toList()) { (entry: Pair<K, V>): K => entry.key }
      }

      /**
       * Gets a [snippet/type/Listed] of all of the values.
       */
      @connected
      public values(): Listed<V> {
        listedMap(toList()) { (entry: Pair<K, V>): V => entry.value }
      }

      /**
       * Converts the [snippet/type/Mapped] to a [snippet/type/Map].
       *
       * It does not need to make a copy if the [snippet/type/Mapped] is already a [snippet/type/Map]
       * because neither can be mutated.
       */
      @connected
      public toMap(): Map<K, V> {
        new Map<K, V>(toList())
      }

      /**
       * Converts the [snippet/type/Mapped] to a [snippet/type/MapBuilder].
       *
       * It must make a copy, even when the [snippet/type/Mapped] is already a [snippet/type/MapBuilder]
       * so that both can be mutated independently.
       */
      @connected
      public toMapBuilder(): MapBuilder<K, V> {
        var builder = new MapBuilder<K, V>();
        let entries = toList();
        for (var i = 0; i < entries.length; i += 1) {
          let entry = entries[i];
          builder[entry.key] = entry.value;
        }
        return builder;
      }

      /**
       * Identical to [snippet/type/Mapped/method/toListBuilder] except for the return value being a [snippet/type/List].
       *
       * Constructs a [Pair][snippet/type/Pair]<[snippet/type/Mapped/typeFormal/K], [snippet/type/Mapped/typeFormal/V]>
       * for each key and value in the [snippet/type/Mapped].
       */
      @connected
      public toList(): List<Pair<K, V>>;

      /**
       * Constructs a [Pair][snippet/type/Pair]<[snippet/type/Mapped/typeFormal/K], [snippet/type/Mapped/typeFormal/V]>
       * for each key and value in the [snippet/type/Mapped].
       */
      @connected
      public toListBuilder(): ListBuilder<Pair<K, V>> {
        toList().toListBuilder()
      }
    }

## Map

*Map* is a read-only key-value collection.

A map's walks, which call back on each key and value in order, are a
`Map`'s alone: nothing changes a `Map`, so no walk sees its map change.
A `MapBuilder` is walked as its `toList()` gives it, which needs no
hashing and calls back with `Pair`s, or as its `toMap()` gives it.

    @connected
    @partialImu
    @mayDowncastTo(false) // Just use core.type Mapped.toMap() if immutable wanted.
    export class Map<K extends MapKey<K>, V> extends Mapped<K, V> {

      /**
       * Preserves entry order when accessed from Temper code.
       */
      @connected
      public constructor(entries: List<Pair<K, V>>);
    }

## Map extensions

Map's generic methods are extensions, as Listed's are, and fail as
their callbacks do, if they may.

`mappedForEach` (`map.forEach { … }`) calls the provided binary function [func] on each key and value for the side effect.

This is more likely to change or be removed before Temper 1.0 than most.

    @extension("forEach")
    @connected
    export let mappedForEach<K extends MapKey<K>, V, E>(mapped: Map<K, V>, func: EntryConsumer<K, V, E>): Void throws E {
      let entries = mapped.toList();
      for (var i = 0; i < entries.length; i += 1) {
        let entry = entries[i];
        try func(entry.key, entry.value);
      }
    }

`mappedToListWith` (`map.toListWith(…)`) is similar to [snippet/type/Map/method/toListBuilderWith].

Calls [func] on each key and value in the [snippet/type/Map].

    @extension("toListWith")
    @connected
    export let mappedToListWith<K extends MapKey<K>, V, T, E>(mapped: Map<K, V>, func: EntryMapper<K, V, T, E>): List<T> throws E {
      try mappedToListBuilderWith(mapped, func).toList()
    }

`mappedToListBuilderWith` (`map.toListBuilderWith(…)`) returns a [snippet/type/ListBuilder]<*T*>.

Calls [func] on each key and value in the [snippet/type/Map].

    @extension("toListBuilderWith")
    @connected
    export let mappedToListBuilderWith<K extends MapKey<K>, V, T, E>(mapped: Map<K, V>, func: EntryMapper<K, V, T, E>): ListBuilder<T> throws E {
      var builder = new ListBuilder<T>();
      try mappedForEach(mapped) { key, value =>
        builder.add(try func(key, value));
      }
      return builder;
    }

## MapBuilder

*MapBuilder* is a read-write key-value collection for building `Map`
objects. Preserves insertion order when accessed from Temper code.

    @connected
    @mayDowncastTo(false) // Provides a bit of protection at least within Temper.
    export class MapBuilder<K extends MapKey<K>, V> extends Mapped<K, V> {

      @connected
      public constructor();

      /** Removes all entries, retaining internal capacity where possible. */
      @connected
      public clear(): Void;

      /**
       * Removes the given entry and returns its value. Throws a
       * [snippet/type/MissingKey] if there's none.
       */
      @connected
      public remove(key: K): V throws MissingKey;

      @connected
      public set(key: K, newValue: V): Void;
    }

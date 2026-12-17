# Lists

Sequences of values: the read-only view `Listed`, the immutable `List`, and
the growable `ListBuilder`. std's `std/collections` has `Queue`.

## Listed

*Listed* is an immutable view of a random-access sequence of values.
A `Listed<String>` may contain strings, a `Listed<Boolean>` may contain
booleans, etc.

The backing object might or might not be mutable. During a function call, an
argument of type `Listed` shouldn't be modified concurrently, although it
might be modified after the end of the call, so receivers *shouldn't* keep
any references to a `Listed` parameter for later use, unless accounting for
possible changes or according to specific contracts defined for particular
use cases.

If you want to keep a reference to a `Listed` argument, it's often best to
call `toList` on it and retain that value instead.

Usually, don't return type `Listed`. It's usually best to return type `List`.

    @connected
    export sealed interface Listed<T> {
      /**
       * The *length* of a listed is the number of items it contains.
       *
       * ```temper
       * let myList: List<String> = ["foo", "bar"];
       * myList.length == 2
       * // ✅ true
       * ```
       */
      @connected
      public get length(): Int;

      /** True if this contains no elements. */
      @connected
      public get isEmpty(): Boolean { length == 0 }

      /**
       * The i<sup>th</sup> element; panics if *i* is outside the range \[0, [length]\).
       *
       * ```temper
       * let ls = ["a", "b", "c"]; // List of length 3
       *
       * // The list is zero-indexed.
       * console.log(ls[0]); //!outputs "a"
       * console.log(ls[1]); //!outputs "b"
       * // ✅
       * ```
       *
       * Out of bounds results in panic, "index 3 out of bounds for length 3"
       * on every backend. Check in advance when handling indices of
       * uncertain origin. Panics can't be handled by code in Temper, although some
       * backend languages can handle their particular implementations of panic.
       *
       * ```temper inert
       * // console.log(ls[-1]);
       * // console.log(ls[ 3]);
       * ```
       */
      @connected
      public get(index: Int): T;

      @connected
      public getOr(index: Int, fallback: T): T;

      /**
       * A new list containing all and only elements from [begin] inclusive
       * to just before [end] exclusive.
       */
      @connected
      public slice(begin: Int, end: Int): List<T>;

      /**
       * Provides an immutable `List` with the values of this `Listed`. If this is
       * already a `List`, typically just returns `this` without any copying.
       */
      @connected
      public toList(): List<T>;

      /**
       * Always creates a new object and backing buffer even if this is already a
       * `ListBuilder`.
       */
      @connected
      public toListBuilder(): ListBuilder<T> {
        let result: ListBuilder<T> = new ListBuilder<T>();
        result.addAll(this);
        result
      }
    }

## Listed extensions

Listed's generic methods are extensions, `xs.map { … }` calling
`listedMap(xs) { … }`: an interface's methods may be overridden, so they
can't be generic, in core as in any library. Code calls each as a
method: the function names are core's own, which no other library can
name. Those that take a callback fail as it does, if it may: `E` is
what it may fail with, and a callback that can't fail makes a call that
can't.

Those that call back walk the list (decided 2026-12-01, #671): they
read item 0, 1, 2, … while the index is less than its length at that
moment, so a callback that changes the `ListBuilder` it walks sees its
changes as they happen, an item it adds walked and one it removes not,
and none throws.

`listedMap` (`listed.map { … }`) maps elements using [transform].

    @extension("map")
    @connected
    export let listedMap<T, O, E>(listed: Listed<T>, transform: Mapper<T, O, E>): List<O> throws E {
      let result = new ListBuilder<O>();
      for (var i = 0; i < listed.length; i += 1) {
        result.add(try transform(listed[i]));
      }
      result.toList()
    }

`listedFilter` (`listed.filter { … }`) gives the elements for which
[predicate] is true, in order.

    @extension("filter")
    @connected
    export let listedFilter<T, E>(listed: Listed<T>, predicate: Predicate<T, E>): List<T> throws E {
      let result = new ListBuilder<T>();
      for (var i = 0; i < listed.length; i += 1) {
        let item = listed[i];
        if (try predicate(item)) {
          result.add(item);
        }
      }
      result.toList()
    }

`listedReduce` (`listed.reduce { … }`) reduces to a single value, starting from the first item. Panics if empty.

    @extension("reduce")
    @connected
    export let listedReduce<T, E>(listed: Listed<T>, accumulate: Accumulator<T, T, E>): T throws E {
      try listedReduceFromIndex(listed, listed[0], 1, accumulate)
    }

`listedReduceFrom` (`listed.reduceFrom(…)`) reduces to a single value, starting from the given initial value.

    @extension("reduceFrom")
    @connected
    export let listedReduceFrom<T, O, E>(listed: Listed<T>, initial: O, accumulate: Accumulator<O, T, E>): O throws E {
      try listedReduceFromIndex(listed, initial, 0, accumulate)
    }

`listedReduceFromIndex` (`listed.reduceFromIndex(…)`) reduces to a single value, starting from the given initial value and
the item at [index].

    @extension("reduceFromIndex")
    @connected
    export let listedReduceFromIndex<T, O, E>(listed: Listed<T>, initial: O, index: Int, accumulate: Accumulator<O, T, E>): O throws E {
      var result = initial;
      for (var i = index; i < listed.length; i += 1) {
        result = try accumulate(result, listed[i]);
      }
      result
    }

`listedJoin` (`listed.join(separator) { … }`) gives each element's
string from [stringify], with [separator] between each two.

    @extension("join")
    @connected
    export let listedJoin<T, E>(listed: Listed<T>, separator: String, stringify: Mapper<T, String, E>): String throws E {
      var result = "";
      for (var i = 0; i < listed.length; i += 1) {
        let text = try stringify(listed[i]);
        result = if (i == 0) { text } else { "${result}${separator}${text}" };
      }
      result
    }

`listedSorted` (`listed.sorted { … }`) returns a sorted version of this
listed. Uses stable sorting.

    @extension("sorted")
    @connected
    export let listedSorted<T, E>(listed: Listed<T>, compare: Comparator<T, E>): List<T> throws E {
      let builder = listed.toListBuilder();
      try builder.sort(compare);
      builder.toList()
    }

## List

*List* is a random-access, immutable sequence of values. List
literals using `[...]` syntax represent immutable `List` instances. For
mutable random-access sequences, see `ListBuilder`.

See also `Listed` for recommendations on `List` vs `Listed` use.

    @connected
    @partialImu
    @mayDowncastTo(false) // Just use Listed::toList if immutable wanted.
    export class List<T> extends Listed<T> {
      private constructor();

      /** Same as `[...]` syntax but provides an explicit type argument. */
      public static nym`of` = _listify;

      @connected
      public get length(): Int;

      /** Panic on index out of bounds. */
      @connected
      public get(index: Int): T;

      @connected
      public toList(): List<T> { this }

      @connected
      public toListBuilder(): ListBuilder<T>;

      // TODO: Move this onto Listed, a walk as `listedMap` is, if wanted.
      /** Fails as [body] does, if it may. */
      @connected
      public forEach<E>(@inlineUnrealizedGoal let body: Consumer<T, E>): Void throws E {
        let n = length;
        var i = 0;
        while (i < n) {
          let el: T = get(i);
          i += 1;
          try body(el);
        }
      }
    }

## ListBuilder

*ListBuilder* is a random-access, mutable, growable sequence of
values.

    @connected
    @mayDowncastTo(false) // Provides a bit of protection at least within Temper.
    export class ListBuilder<T> extends Listed<T> {

      @connected
      public constructor();
      // TODO: Maybe a constructor taking initial content, now that default
      // arguments work: `constructor(initialContent: Listed<T> = [])`.

      /** Panics for `at` less than 0 or greater than `length`. */
      @connected
      public add(newValue: T, at: Int = length): Void;

      /**
       * Panics for `at` less than 0 or greater than `length`. Given this
       * builder, adds a copy of its values.
       */
      @connected
      public addAll(newValues: Listed<T>, at: Int = length): Void;

      /** Removes all values, retaining internal capacity where possible. */
      @connected
      public clear(): Void;

      /**
       * Removes the last value if any, and returns it. Expected to be constant
       * time. Panics if empty.
       */
      @connected
      public removeLast(): T;

      /**
       * Reverses this list builder in place.
       */
      @connected
      public reverse(): Void;

      /** Panics on index out of bounds. */
      @connected
      public set(index: Int, newValue: T): Void;

      /**
       * Sorts in place. Uses stable sorting. Panics if `compare` adds or
       * removes values. Fails as [compare] does, if it may, leaving the
       * order unspecified.
       */
      @connected
      public sort<E>(compare: Comparator<T, E>): Void throws E;

      /**
       * Removes `removeCount` items starting at `index`, or until the end of the
       * current items. Returns the removed items, and `newValues` are put in their
       * place, as they were before the call if they're this builder. The `index`
       * is clamped to current bounds.
       */
      @connected
      public splice(
        index: Int = 0,
        removeCount: Int = length,
        newValues: Listed<T> = [],
      ): List<T>;

      @connected
      public get length(): Int;

      @connected
      public toList(): List<T>;

      @connected
      public toListBuilder(): ListBuilder<T>;
    }

import {indexOutOfBounds} from "./core.js";

// Walks (`map`, `filter`, `join`, and the `reduce`s) read item 0, 1, 2,
// … while the index is less than the list's length at that moment, so a
// callback that changes the builder it walks sees its changes as they
// happen.

/**
 * Implements extension method core.type Listed.map()
 * @template T
 * @template R
 * @param {T[]} ls
 * @param {(prev: T) => R} transform
 * @returns {Readonly<R[]>}
 */
export const listedMap = (ls, transform) => {
  let mapped = [];
  for (let i = 0; i < ls.length; ++i) {
    mapped.push(transform(ls[i]));
  }
  return Object.freeze(mapped);
}

/**
 * Implements extension method core.type Listed.reduce(), panicking if
 * empty, as reading the first value does, where `Array.reduce` throws a
 * `TypeError`.
 * @template T
 * @param {readonly T[]} ls
 * @param {(prev: T, cur: T) => T} accumulate
 * @returns {T}
 */
export const listedReduce = (ls, accumulate) => {
  if (!ls.length) {
    indexOutOfBounds(0, 0);
  }
  return reduceFrom(ls, ls[0], 1, accumulate);
}

/**
 * Implements extension method core.type Listed.reduceFrom()
 * @template T, R
 * @param {readonly T[]} ls
 * @param {R} initial
 * @param {(prev: R, cur: T) => R} accumulate
 * @returns {R}
 */
export const listedReduceFrom = (ls, initial, accumulate) => {
  return reduceFrom(ls, initial, 0, accumulate);
}

/**
 * Implements extension method core.type Listed.reduceFromIndex(), from
 * `index`, none past the end; a negative index fails as `listedGet` does.
 * @template T, R
 * @param {readonly T[]} ls
 * @param {R} initial
 * @param {number} index
 * @param {(prev: R, cur: T) => R} accumulate
 * @returns {R}
 */
export const listedReduceFromIndex = (ls, initial, index, accumulate) => {
  if (index < 0) {
    listedGet(ls, index);
  }
  return reduceFrom(ls, initial, index, accumulate);
}

/**
 * Reduces from `index`, a walk as `listedMap`'s.
 * @template T, R
 * @param {readonly T[]} ls
 * @param {R} initial
 * @param {number} index
 * @param {(prev: R, cur: T) => R} accumulate
 * @returns {R}
 */
const reduceFrom = (ls, initial, index, accumulate) => {
  let result = initial;
  for (let i = index; i < ls.length; ++i) {
    result = accumulate(result, ls[i]);
  }
  return result;
}

/**
 * Implements extension method core.type Listed.sort()
 * @template T
 * @param {T[]} ls
 * @param {(lhs: T, rhs: T) => number} compare
 */
export const listedSorted = (ls, compare) => {
  return Object.freeze(ls.slice().sort(compare));
}

/**
 * Implements extension method core.type Listed.toList()
 * @template T
 * @param {T[] | Readonly<T[]>} ls
 * @returns {Readonly<T[]>}
 */
export const listedToList = (ls) => {
  if (Object.isFrozen(ls)) {
    return ls;
  } else {
    return listBuilderToList(ls);
  }
}


/**
 * Implements extension method core.type ListBuilder.add()
 * @template T
 * @param {T[]} ls
 * @param {T} newItem
 * @param {number | null} [at]
 */
export const listBuilderAdd = (ls, newItem, at) => {
  if (at == null) {
    // Technically, we could also use splice instead of push for this case.
    // Which is better might depend on minifiers and/or execution speed.
    ls.push(newItem);
  } else {
    if (at < 0 || at > ls.length) {
      indexOutOfBounds(at, ls.length);
    }
    ls.splice(at, 0, newItem);
  }
}

/**
 * Pushes `items[from..to]` onto `ls` one at a time, as `push(...items)`
 * overflows the stack past about 120,000 arguments.
 * @template T
 * @param {T[]} ls
 * @param {readonly T[]} items
 * @param {number} [from]
 * @param {number} [to]
 */
const pushAll = (ls, items, from = 0, to = items.length) => {
  for (let i = from; i < to; ++i) {
    ls.push(items[i]);
  }
}

/**
 * Inserts `items` into `ls` at `at`, with `ls` itself copied first.
 * @template T
 * @param {T[]} ls
 * @param {number} at
 * @param {readonly T[]} items
 */
const insertAll = (ls, at, items) => {
  if (at === ls.length) {
    pushAll(ls, items);
  } else if (items.length) {
    const inserted = items === ls ? ls.slice() : items;
    const tail = ls.splice(at);
    pushAll(ls, inserted);
    pushAll(ls, tail);
  }
}

/**
 * Implements extension method core.type ListBuilder.addAll()
 * @template T
 * @param {T[]} ls
 * @param {T[]} newItems
 * @param {number | null} [at]
 */
export const listBuilderAddAll = (ls, newItems, at) => {
  if (at == null) {
    pushAll(ls, newItems);
  } else {
    if (at < 0 || at > ls.length) {
      indexOutOfBounds(at, ls.length);
    }
    insertAll(ls, at, newItems);
  }
}

/**
 * Implements extension method core.type Listed.filter()
 * @template T
 * @param {T[]} ls
 * @param {(T) => boolean} predicate
 * @returns {Readonly<T[]>}
 */
export const listedFilter = (ls, predicate) => {
  let filtered = [];
  for (let i = 0; i < ls.length; ++i) {
    let element = ls[i];
    if (predicate(element)) {
      filtered.push(element);
    }
  }
  // An immutable list, all kept, is kept as is.
  if (filtered.length === ls.length && Object.isFrozen(ls)) {
    return ls;
  }
  return Object.freeze(filtered);
}

/**
 * Implements extension method core.type Listed.get()
 * @template T
 * @param {T[]} ls
 * @param {number} i
 * @returns {T}
 */
export const listedGet = (ls, i) => {
  let { length } = ls;
  if (0 <= i && i < length) {
    return ls[i];
  }
  return indexOutOfBounds(i, length);
}

/**
 * Implements extension method core.type Listed.getOr(), whose fallback
 * may be null where `T` isn't.
 * @template T, R
 * @param {T[]} ls
 * @param {number} i
 * @param {R} fallback
 * @returns {T | R}
 */
export const listedGetOr = (ls, i, fallback) => {
  let { length } = ls;
  return 0 <= i && i < length ? ls[i] : fallback;
}

/**
 * Implements extension method core.type List.isEmpty()
 * @template T
 * @param {T[]} ls
 * @returns {boolean}
 */
export const listIsEmpty = (ls) => {
  return !ls.length;
}

/**
 * Implements extension method core.type Listed.join()
 * @template T
 * @param {T[]} ls
 * @param {string} separator
 * @param {(T) => string} elementStringifier
 * @returns {string}
 */
export const listedJoin = (ls, separator, elementStringifier) => {
  let joined = "";
  for (let i = 0; i < ls.length; ++i) {
    if (i) {
      joined += separator;
    }
    let element = ls[i];
    let stringifiedElement = elementStringifier(element);
    joined += stringifiedElement;
  }
  return joined;
}

/**
 * @template T
 * @param {T[]} ls
 */
// Implements extension method core.type ListBuilder.clear()
export const listBuilderClear = (ls) => {
  ls.length = 0;
}

/**
 * Implements extension method core.type ListBuilder.removeLast()
 * @template T
 * @param {T[]} ls
 * @returns {T}
 */
export const listBuilderRemoveLast = (ls) => {
  if (ls.length) {
    return ls.pop();
  }
  return indexOutOfBounds(-1, 0);
}

/**
 * Implements extension method core.type ListBuilder.reverse()
 * @template T
 * @param {T[]} ls
 */
export const listBuilderReverse = (ls) => {
  let { length } = ls;
  let lastIndex = length - 1;
  let mid = length >> 1;
  for (let i = 0; i < mid; ++i) {
    let j = lastIndex - i;
    let a = ls[i];
    ls[i] = ls[j];
    ls[j] = a;
  }
}

/**
 * Implements extension method core.type ListBuilder.sort(): JS's sort is
 * stable. A comparison that changes the builder's length panics, as Java's and
 * Python's sorts fail, rather than leaving what it added among the items.
 * @template T
 * @param {T[]} ls
 * @param {(a: T, b: T) => number} compare
 */
export const listBuilderSort = (ls, compare) => {
  let { length } = ls;
  ls.sort(compare);
  if (ls.length !== length) {
    throw new Error("ListBuilder changed length during sort");
  }
}

/**
 * Implements extension method core.type ListBuilder.set()
 * @template T
 * @param {T[]} ls
 * @param {number} i
 * @param {T} newValue
 */
export const listBuilderSet = (ls, i, newValue) => {
  if (0 <= i && i < ls.length) {
    ls[i] = newValue;
  } else {
    indexOutOfBounds(i, ls.length);
  }
}

/**
 * Implements extension method core.type ListBuilder.removeLast()
 * @template T
 * @param {T[]} ls
 * @param {number | null} [index]
 * @param {number | null} [removeCount]
 * @param {readonly T[] | null} [newValues]
 * @returns {Readonly<T[]>}
 */
export const listBuilderSplice = (ls, index, removeCount, newValues) => {
  // Missing count is all, but explicit undefined is 0, so give explicit length.
  if (removeCount == null) {
    removeCount = ls.length;
  }
  // Where splice starts, which the new values go in at: clamped to the
  // bounds, as core says, so a negative index is the start, not counted
  // from the end, as JS's own `splice` takes it.
  const start = Math.min(Math.max(Math.trunc(index ?? 0), 0), ls.length);
  // Copied first if it's the builder itself, as splice changes it.
  const values = newValues === ls ? ls.slice() : newValues;
  const removed = ls.splice(start, removeCount);
  if (values) {
    insertAll(ls, start, values);
  }
  return Object.freeze(removed);
}

/**
 * Implements extension method core.type ListBuilder.toList()
 * @template T
 * @param {T[]} ls
 * @returns {Readonly<T[]>}
 */
export const listBuilderToList = (ls) => {
  return Object.freeze(ls.slice());
}

/**
 * Implements extension method core.type Listed.slice()
 * @template T
 * @param {T[]} ls
 * @param {number} startInclusive
 * @param {number} endExclusive
 * @returns {Readonly<T[]>}
 */
export const listedSlice = (ls, startInclusive, endExclusive) => {
  if (startInclusive < 0) {
    startInclusive = 0;
  }
  if (endExclusive < 0) {
    endExclusive = 0;
  }
  return Object.freeze(ls.slice(startInclusive, endExclusive));
}

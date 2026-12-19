using System;
using System.Collections;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
#if NET6_0_OR_GREATER
using System.Diagnostics.CodeAnalysis;
#endif

#if NET6_0_OR_GREATER
#nullable enable
#endif

namespace TemperLang.Core
{
    /// <summary>
    /// A Temper <c>T?</c> where C# has no nullable form for every <c>T</c>:
    /// a generic <c>T?</c>, and any <c>X?</c> inside a type argument or
    /// function type, as <c>IReadOnlyList&lt;Optional&lt;int&gt;&gt;</c> for
    /// <c>List&lt;Int?&gt;</c>. A plain value converts to one, and a null to
    /// none, so hosts may pass <c>5</c>, <c>"a"</c>, or a null
    /// <c>string?</c>; <see cref="Optional.None"/> is none for any
    /// <c>T</c>. <c>default</c> is none too, but where C# types it by a
    /// <c>T</c> first, as in a lambda's <c>i &gt; 0 ? i : default</c>
    /// returning an <c>Optional&lt;int&gt;</c>, it's <c>T</c>'s default,
    /// <c>Some(0)</c>, as <c>int? x = b ? i : default</c> gives 0 in plain
    /// C#; write <see cref="Optional.None"/> there. Names follow DotNext's
    /// <c>Optional&lt;T&gt;</c> where they mean the same.
    /// </summary>
    public readonly struct Optional<T> : IEquatable<Optional<T>>
    {
        private readonly T value;

        /// <summary>Whether there's a value; false for none.</summary>
        public bool HasValue { get; }

        internal Optional(T value)
        {
            this.value = value;
            HasValue = true;
        }

        /// <summary>No value, as <c>default</c> is.</summary>
        public static Optional<T> None => default(Optional<T>);

        /// <summary>The value; throws <see cref="InvalidOperationException"/>
        /// for none, as <c>Nullable&lt;T&gt;.Value</c> does.</summary>
        public T Value
        {
            get
            {
                if (!HasValue)
                {
                    throw new InvalidOperationException("Optional has no value.");
                }
                return value;
            }
        }

        /// <summary>The value, if there is one.</summary>
#if NET6_0_OR_GREATER
        public bool TryGet([MaybeNullWhen(false)] out T value)
#else
        public bool TryGet(out T value)
#endif
        {
            value = this.value;
            return HasValue;
        }

        /// <summary>The value, or <paramref name="defaultValue"/> for none.</summary>
        public T Or(T defaultValue) => HasValue ? value : defaultValue;

        /// <summary>The value converted, or none for none (and for a null
        /// result). Generated code converts a function value this way,
        /// where generic and concrete code write its type apart.</summary>
        public Optional<TResult> Convert<TResult>(Func<T, TResult> converter)
        {
            if (!HasValue)
            {
                return default(Optional<TResult>);
            }
            var result = converter(value);
            return result is null ? default(Optional<TResult>) : new Optional<TResult>(result);
        }

        /// <summary>The value as an <c>object</c>, or null for none, where
        /// boxing the optional itself would give a box that's never null.
        /// Generated code gives a generic <c>T?</c> as an <c>AnyValue?</c>,
        /// or an interface's <c>X?</c>, this way.</summary>
#if NET6_0_OR_GREATER
        public object? ToObject() => HasValue ? value : null;
#else
        public object ToObject() => HasValue ? value : null;
#endif

        /// <summary>Whether both are none, or both have equal values.</summary>
        public bool Equals(Optional<T> other) =>
            HasValue == other.HasValue
            && (!HasValue || EqualityComparer<T>.Default.Equals(value, other.value));

        /// <summary>Whether <paramref name="other"/> is an equal
        /// <c>Optional&lt;T&gt;</c>, so equality is symmetric: never a
        /// plain <c>T</c>, and never null, as for any object (test for none
        /// by <see cref="HasValue"/>).</summary>
#if NET6_0_OR_GREATER
        public override bool Equals(object? other) =>
#else
        public override bool Equals(object other) =>
#endif
            other is Optional<T> o && Equals(o);

#if NET6_0_OR_GREATER
        public override int GetHashCode() =>
            HasValue ? EqualityComparer<T>.Default.GetHashCode(value!) : 0;

        /// <summary>The value's text, or empty for none, as
        /// <c>Nullable&lt;T&gt;</c>'s.</summary>
        public override string ToString() => HasValue ? value!.ToString() ?? "" : "";
#else
        public override int GetHashCode() =>
            HasValue ? EqualityComparer<T>.Default.GetHashCode(value) : 0;

        /// <summary>The value's text, or empty for none, as
        /// <c>Nullable&lt;T&gt;</c>'s.</summary>
        public override string ToString() => HasValue ? value.ToString() ?? "" : "";
#endif

        /// <summary><see cref="Optional.None"/> as any <c>Optional&lt;T&gt;</c>.</summary>
        public static implicit operator Optional<T>(OptionalNone none) => default(Optional<T>);

        /// <summary>A value, or none for null, as <c>Optional.Of</c>
        /// gives. (A value type's <c>T?</c>, and any interface, as C#
        /// converts nothing from one, take <c>Optional.Of</c>.)</summary>
#if NET6_0_OR_GREATER
        public static implicit operator Optional<T>(T? value) =>
            value is null ? default(Optional<T>) : new Optional<T>(value);
#else
        public static implicit operator Optional<T>(T value) =>
            value == null ? default(Optional<T>) : new Optional<T>(value);
#endif

        /// <summary>The value; throws for none.</summary>
        public static explicit operator T(in Optional<T> optional) => optional.Value;
    }

    /// <summary>The type of <see cref="Optional.None"/>, which converts to
    /// every <c>Optional&lt;T&gt;</c>.</summary>
    public readonly struct OptionalNone { }

    /// <summary>Making optionals, and converting them to and from
    /// <c>T?</c>, one at a time or a whole list or dictionary at once.
    /// Value types' <c>OrNull</c> and <c>AsNullables</c> are in
    /// <see cref="OptionalExtensions"/>.</summary>
    public static class Optional
    {
        /// <summary>No value, for any <c>Optional&lt;T&gt;</c>.</summary>
        public static OptionalNone None => default(OptionalNone);

        /// <summary>A value, which mustn't be null.</summary>
        public static Optional<T> Some<T>(T value) =>
            value != null ? new Optional<T>(value) : throw new ArgumentNullException(nameof(value));

        /// <summary>None for null, else the value.</summary>
        public static Optional<T> Of<T>(T? value) where T : struct =>
            value.HasValue ? new Optional<T>(value.Value) : default(Optional<T>);

        /// <summary>None for null, else the value.</summary>
#if NET6_0_OR_GREATER
        public static Optional<T> Of<T>(T? value) where T : class =>
#else
        public static Optional<T> Of<T>(T value) where T : class =>
#endif
            value != null ? new Optional<T>(value) : default(Optional<T>);

        /// <summary>An optional of a subtype as one of its supertype, as
        /// generated code gives a <c>W?</c> as a <c>U?</c> for <c>W extends
        /// U</c>.</summary>
        public static Optional<TSuper> Up<T, TSuper>(in Optional<T> optional) where T : TSuper =>
            optional.HasValue ? new Optional<TSuper>(optional.Value) : default(Optional<TSuper>);

        /// <summary>A function value of type <typeparamref name="TFrom"/>
        /// as one of type <typeparamref name="TTo"/>, where generic and
        /// concrete code write its type apart: the function a wrapper
        /// wraps, if it's of that type, else <paramref name="wrap"/>'s
        /// wrapper, which remembers it. So a function passed through
        /// generic code and back, any number of times, is at most one
        /// wrapper deep. Generated code converts function values this
        /// way.</summary>
        public static TTo Wrap<TFrom, TTo>(TFrom f, Func<TFrom, TTo> wrap)
            where TFrom : class
            where TTo : class
        {
            if (Wrapped.TryGetValue(f, out var inner) && inner is TTo original)
            {
                return original;
            }
            var wrapper = wrap(f);
            Wrapped.Add(wrapper, f);
            return wrapper;
        }

        // Each wrapper's function, held as long as the wrapper is.
        private static readonly ConditionalWeakTable<object, object> Wrapped =
            new ConditionalWeakTable<object, object>();

        /// <summary>A value type's <c>OrNull</c>, which generated code
        /// calls.</summary>
        public static T? ToNullable<T>(in Optional<T> optional) where T : struct =>
            optional.HasValue ? optional.Value : (T?)null;

        /// <summary>A view of <paramref name="list"/> with none for null,
        /// following later changes to it.</summary>
        public static IReadOnlyList<Optional<T>> AsOptionals<T>(this IReadOnlyList<T?> list)
            where T : struct =>
            new ReadOnlyListView<T?, Optional<T>>(list, OfValue<T>.It);

        /// <summary>A view of <paramref name="list"/> with none for null,
        /// following later changes to it.</summary>
#if NET6_0_OR_GREATER
        public static IReadOnlyList<Optional<T>> AsOptionals<T>(this IReadOnlyList<T?> list)
            where T : class =>
            new ReadOnlyListView<T?, Optional<T>>(list, OfRef<T>.It);
#else
        public static IReadOnlyList<Optional<T>> AsOptionals<T>(this IReadOnlyList<T> list)
            where T : class =>
            new ReadOnlyListView<T, Optional<T>>(list, OfRef<T>.It);
#endif

        /// <summary>A view of <paramref name="list"/> with none for null,
        /// writes going through to it, as a <c>ListBuilder</c> needs.</summary>
        public static ListView<T?, Optional<T>> AsOptionals<T>(this List<T?> list) where T : struct =>
            new ListView<T?, Optional<T>>(list, OfValue<T>.It, OrNullValue<T>.It);

        /// <summary>A view of <paramref name="list"/> with none for null,
        /// writes going through to it, as a <c>ListBuilder</c> needs.</summary>
#if NET6_0_OR_GREATER
        public static ListView<T?, Optional<T>> AsOptionals<T>(this List<T?> list) where T : class =>
            new ListView<T?, Optional<T>>(list, OfRef<T>.It, OrNullRef<T>.It);
#else
        public static ListView<T, Optional<T>> AsOptionals<T>(this List<T> list) where T : class =>
            new ListView<T, Optional<T>>(list, OfRef<T>.It, OrNullRef<T>.It);
#endif

        /// <summary>A view of <paramref name="map"/> with none for null
        /// values, following later changes to it.</summary>
        public static IReadOnlyDictionary<K, Optional<V>> AsOptionals<K, V>(
            this IReadOnlyDictionary<K, V?> map) where V : struct =>
            new ReadOnlyDictionaryView<K, V?, Optional<V>>(map, OfValue<V>.It);

        /// <summary>A view of <paramref name="map"/> with none for null
        /// values, following later changes to it.</summary>
        public static IReadOnlyDictionary<K, Optional<V>> AsOptionals<K, V>(
#if NET6_0_OR_GREATER
            this IReadOnlyDictionary<K, V?> map) where V : class =>
            new ReadOnlyDictionaryView<K, V?, Optional<V>>(map, OfRef<V>.It);
#else
            this IReadOnlyDictionary<K, V> map) where V : class =>
            new ReadOnlyDictionaryView<K, V, Optional<V>>(map, OfRef<V>.It);
#endif

        /// <summary>The value, or null for none.</summary>
#if NET6_0_OR_GREATER
        public static T? OrNull<T>(this in Optional<T> optional) where T : class? =>
#else
        public static T OrNull<T>(this in Optional<T> optional) where T : class =>
#endif
            optional.HasValue ? optional.Value : null;

        /// <summary>A view of <paramref name="list"/> with null for none,
        /// following later changes to it.</summary>
#if NET6_0_OR_GREATER
        public static IReadOnlyList<T?> AsNullables<T>(this IReadOnlyList<Optional<T>> list)
            where T : class =>
            new ReadOnlyListView<Optional<T>, T?>(list, OrNullRef<T>.It);
#else
        public static IReadOnlyList<T> AsNullables<T>(this IReadOnlyList<Optional<T>> list)
            where T : class =>
            new ReadOnlyListView<Optional<T>, T>(list, OrNullRef<T>.It);
#endif

        /// <summary>A view of <paramref name="map"/> with null for none,
        /// following later changes to it.</summary>
#if NET6_0_OR_GREATER
        public static IReadOnlyDictionary<K, V?> AsNullables<K, V>(
            this IReadOnlyDictionary<K, Optional<V>> map) where V : class =>
            new ReadOnlyDictionaryView<K, Optional<V>, V?>(map, OrNullRef<V>.It);
#else
        public static IReadOnlyDictionary<K, V> AsNullables<K, V>(
            this IReadOnlyDictionary<K, Optional<V>> map) where V : class =>
            new ReadOnlyDictionaryView<K, Optional<V>, V>(map, OrNullRef<V>.It);
#endif

        // One delegate per type, so views allocate nothing per item.
        internal static class OfValue<T> where T : struct
        {
            internal static readonly Func<T?, Optional<T>> It = Of;
        }

        internal static class OfRef<T> where T : class
        {
#if NET6_0_OR_GREATER
            internal static readonly Func<T?, Optional<T>> It = Of;
#else
            internal static readonly Func<T, Optional<T>> It = Of;
#endif
        }

        internal static class OrNullValue<T> where T : struct
        {
            internal static readonly Func<Optional<T>, T?> It = o => o.HasValue ? o.Value : (T?)null;
        }

        internal static class OrNullRef<T> where T : class
        {
#if NET6_0_OR_GREATER
            internal static readonly Func<Optional<T>, T?> It = o => o.HasValue ? o.Value : null;
#else
            internal static readonly Func<Optional<T>, T> It = o => o.HasValue ? o.Value : null;
#endif
        }
    }

    /// <summary><see cref="Optional"/>'s conversions back to <c>T?</c> for
    /// value types, which C# can't overload by constraint in one class.</summary>
    public static class OptionalExtensions
    {
        /// <summary>The value, or null for none.</summary>
        public static T? OrNull<T>(this in Optional<T> optional) where T : struct =>
            optional.HasValue ? optional.Value : (T?)null;

        /// <summary>A view of <paramref name="list"/> with null for none,
        /// following later changes to it.</summary>
        public static IReadOnlyList<T?> AsNullables<T>(this IReadOnlyList<Optional<T>> list)
            where T : struct =>
            new ReadOnlyListView<Optional<T>, T?>(list, Optional.OrNullValue<T>.It);

        /// <summary>A view of <paramref name="map"/> with null for none,
        /// following later changes to it.</summary>
        public static IReadOnlyDictionary<K, V?> AsNullables<K, V>(
            this IReadOnlyDictionary<K, Optional<V>> map) where V : struct =>
            new ReadOnlyDictionaryView<K, Optional<V>, V?>(map, Optional.OrNullValue<V>.It);
    }

    internal sealed class ReadOnlyListView<A, B> : IReadOnlyList<B>
    {
        private readonly IReadOnlyList<A> list;
        private readonly Func<A, B> to;

        internal ReadOnlyListView(IReadOnlyList<A> list, Func<A, B> to)
        {
            this.list = list ?? throw new ArgumentNullException(nameof(list));
            this.to = to;
        }

        public B this[int index] => to(list[index]);
        public int Count => list.Count;

        public IEnumerator<B> GetEnumerator()
        {
            foreach (var a in list)
            {
                yield return to(a);
            }
        }

        IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    }

    /// <summary>A host list seen with each item converted, reads and
    /// writes both going through, as <c>Optional.AsOptionals</c> gives
    /// for a <c>List&lt;int?&gt;</c>. It's both an <c>IList</c>, for a
    /// Temper <c>ListBuilder</c>, and an <c>IReadOnlyList</c>, for a
    /// <c>List</c>.</summary>
    public sealed class ListView<TSource, TResult> : IList<TResult>, IReadOnlyList<TResult>
    {
        private readonly List<TSource> list;
        private readonly Func<TSource, TResult> to;
        private readonly Func<TResult, TSource> from;

        internal ListView(List<TSource> list, Func<TSource, TResult> to, Func<TResult, TSource> from)
        {
            this.list = list ?? throw new ArgumentNullException(nameof(list));
            this.to = to;
            this.from = from;
        }

        public TResult this[int index]
        {
            get => to(list[index]);
            set => list[index] = from(value);
        }

        public int Count => list.Count;
        public bool IsReadOnly => false;
        public void Add(TResult item) => list.Add(from(item));
        public void Clear() => list.Clear();
        public bool Contains(TResult item) => list.Contains(from(item));
        public int IndexOf(TResult item) => list.IndexOf(from(item));
        public void Insert(int index, TResult item) => list.Insert(index, from(item));
        public bool Remove(TResult item) => list.Remove(from(item));
        public void RemoveAt(int index) => list.RemoveAt(index);

        public void CopyTo(TResult[] array, int arrayIndex)
        {
            for (int i = 0; i < list.Count; i++)
            {
                array[arrayIndex + i] = to(list[i]);
            }
        }

        public IEnumerator<TResult> GetEnumerator()
        {
            foreach (var a in list)
            {
                yield return to(a);
            }
        }

        IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    }

    internal sealed class ReadOnlyDictionaryView<K, A, B> : IReadOnlyDictionary<K, B>
    {
        private readonly IReadOnlyDictionary<K, A> map;
        private readonly Func<A, B> to;

        internal ReadOnlyDictionaryView(IReadOnlyDictionary<K, A> map, Func<A, B> to)
        {
            this.map = map ?? throw new ArgumentNullException(nameof(map));
            this.to = to;
        }

        public B this[K key] => to(map[key]);
        public IEnumerable<K> Keys => map.Keys;

        public IEnumerable<B> Values
        {
            get
            {
                foreach (var a in map.Values)
                {
                    yield return to(a);
                }
            }
        }

        public int Count => map.Count;
        public bool ContainsKey(K key) => map.ContainsKey(key);

#if NET6_0_OR_GREATER
        public bool TryGetValue(K key, [MaybeNullWhen(false)] out B value)
        {
            if (map.TryGetValue(key, out var a))
            {
                value = to(a);
                return true;
            }
            value = default(B)!;
            return false;
        }
#else
        public bool TryGetValue(K key, out B value)
        {
            if (map.TryGetValue(key, out var a))
            {
                value = to(a);
                return true;
            }
            value = default(B);
            return false;
        }
#endif

        public IEnumerator<KeyValuePair<K, B>> GetEnumerator()
        {
            foreach (var kv in map)
            {
                yield return new KeyValuePair<K, B>(kv.Key, to(kv.Value));
            }
        }

        IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
    }
}

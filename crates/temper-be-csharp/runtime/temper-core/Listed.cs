using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Collections.ObjectModel;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Text;

namespace TemperLang.Core
{
    public static class Listed
    {
        public static void Add<T>(this IList<T> list, T item, int? index = null)
        {
            int at = index ?? list.Count;
            if (at < 0 || at > list.Count)
            {
                Core.IndexOutOfBounds(at, list.Count);
            }
            // Swap order.
            list.Insert(at, item);
        }

        public static void AddAll<T>(
            this IList<T> list,
            IEnumerable<T> collection,
            int? index = null
        )
        {
            int ind = index ?? list.Count;
            if (ind < 0 || ind > list.Count)
            {
                Core.IndexOutOfBounds(ind, list.Count);
            }
            if (ind == list.Count)
            {
                // Customize in case `.Add` is more efficient then `.Insert` for
                // some concrete types. Could it ever matter??? Don't know.
                AddAllAtBack(list, collection);
            }
            else if (list is List<T> concreteList)
            {
                concreteList.InsertRange(ind, collection);
            }
            else
            {
                // TODO C# unit test directly on this functionality.
                foreach (T item in collection)
                {
                    list.Insert(ind, item);
                    ind += 1;
                }
            }
        }

        internal static void AddAllAtBack<T>(this IList<T> list, IEnumerable<T> collection)
        {
            if (list is List<T> concreteList)
            {
                concreteList.AddRange(collection);
            }
            else
            {
                foreach (T item in collection)
                {
                    list.Add(item);
                }
            }
        }

        /// <summary>
        /// Wraps in ReadOnlyCollection if the list isn't already an instance of
        /// IReadOnlyList.
        /// </summary>
        public static IReadOnlyList<T> AsReadOnly<T>(this IList<T> list) =>
            // List<T> is also IReadOnlyList<T>.
            list as IReadOnlyList<T>
            ?? new ReadOnlyCollection<T>(list);

        /// <summary>
        /// Returns a new ReadOnlyCollection of the values.
        /// </summary>
        public static IReadOnlyList<T> CreateReadOnlyList<T>(params T[] values) =>
            new ReadOnlyCollection<T>(values);

        /// <summary>
        /// Applied action to each element of list in order.
        /// </summary>
        public static void ForEach<T>(this IReadOnlyList<T> list, Action<T> action)
        {
            foreach (T element in list)
            {
                action(element);
            }
        }

        /// <summary>
        /// The value at <paramref name="index"/>, panicking out of bounds,
        /// where the indexer throws. Not an extension, as generated code
        /// calls it statically, so consumers' lists gain no members. One
        /// unsigned compare covers a negative index too.
        /// </summary>
        [MethodImpl(MethodImplOptions.AggressiveInlining)]
        public static T Get<T>(IReadOnlyList<T> list, int index)
        {
            if ((uint)index >= (uint)list.Count)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            return list[index];
        }

        [MethodImpl(MethodImplOptions.AggressiveInlining)]
        public static T Get<T>(IList<T> list, int index)
        {
            if ((uint)index >= (uint)list.Count)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            return list[index];
        }

        // Both of the others apply to a List, so neither would be chosen;
        // this one calls it directly, not through an interface.
        [MethodImpl(MethodImplOptions.AggressiveInlining)]
        public static T Get<T>(List<T> list, int index)
        {
            if ((uint)index >= (uint)list.Count)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            return list[index];
        }

        /// <summary>
        /// Sets the value at <paramref name="index"/>, panicking out of
        /// bounds, where the indexer throws, as <see cref="Get{T}(IList{T}, int)"/>.
        /// </summary>
        [MethodImpl(MethodImplOptions.AggressiveInlining)]
        public static void Set<T>(IList<T> list, int index, T value)
        {
            if ((uint)index >= (uint)list.Count)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            list[index] = value;
        }

        [MethodImpl(MethodImplOptions.AggressiveInlining)]
        public static void Set<T>(List<T> list, int index, T value)
        {
            if ((uint)index >= (uint)list.Count)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            list[index] = value;
        }

        // Walks (Map, Filter, Join, and the Reduces) read item 0, 1, 2,
        // ... while the index is less than the list's count at that
        // moment, so a callback that changes the builder it walks sees
        // its changes as they happen, where an enumerator would throw.
        //
        // A builder reaches them as it reaches every other: those that are
        // Listed's members (Filter, Reduce, and Join, as Get, GetOr, Slice,
        // and Sorted) have an IList overload, since a builder they're
        // called on is passed as it is, and those that are core's functions
        // of a Listed (Map and the ReduceFroms) get it as tmpl upcasts it
        // to their parameter's type, AsReadOnly, a cast for a List<T>.

        /// <summary>
        /// Temper's map, a walk.
        /// </summary>
        public static IReadOnlyList<TOut> Map<T, TOut>(IReadOnlyList<T> list, Func<T, TOut> transform)
        {
            var result = ImmutableList.CreateBuilder<TOut>();
            for (int i = 0; i < list.Count; i += 1)
            {
                result.Add(transform(list[i]));
            }
            return result.ToImmutable();
        }

        /// <summary>
        /// Temper's filter, a walk.
        /// </summary>
        public static IReadOnlyList<T> Filter<T>(IReadOnlyList<T> list, Func<T, bool> predicate)
        {
            var result = ImmutableList.CreateBuilder<T>();
            for (int i = 0; i < list.Count; i += 1)
            {
                T item = list[i];
                if (predicate(item))
                {
                    result.Add(item);
                }
            }
            return result.ToImmutable();
        }

        public static IReadOnlyList<T> Filter<T>(IList<T> list, Func<T, bool> predicate) =>
            Filter(list.AsReadOnly(), predicate);

        /// <summary>
        /// Reduces from the first value, a walk, panicking if there's
        /// none, as reading it does.
        /// </summary>
        public static T Reduce<T>(IReadOnlyList<T> list, Func<T, T, T> accumulate)
        {
            if (list.Count == 0)
            {
                Core.IndexOutOfBounds(0, 0);
            }
            return ReduceFromIndex(list, list[0], 1, accumulate);
        }

        public static T Reduce<T>(IList<T> list, Func<T, T, T> accumulate) =>
            Reduce(list.AsReadOnly(), accumulate);

        /// <summary>
        /// Reduces from <paramref name="initial"/>, a walk.
        /// </summary>
        public static TOut ReduceFrom<T, TOut>(
            IReadOnlyList<T> list,
            TOut initial,
            Func<TOut, T, TOut> accumulate
        ) => ReduceFromIndex(list, initial, 0, accumulate);

        public static T GetOr<T>(this IReadOnlyList<T> list, int index, T alternative)
        {
            if (index < 0 || index >= list.Count)
            {
                return alternative;
            }
            else
            {
                return list[index];
            }
        }

        public static T GetOr<T>(this IList<T> list, int index, T alternative) =>
            list.AsReadOnly().GetOr(index, alternative);

        /// Temper's getOr with a null fallback, for a value type's items.
        public static T? GetValueOrNull<T>(this IReadOnlyList<T> list, int index) where T : struct =>
            index >= 0 && index < list.Count ? list[index] : null;

        public static T? GetValueOrNull<T>(this IList<T> list, int index) where T : struct =>
            list.AsReadOnly().GetValueOrNull(index);

        /// Temper's getOr with a null fallback, for a reference type's items.
        public static T? GetOrNull<T>(this IReadOnlyList<T> list, int index) where T : class =>
            index >= 0 && index < list.Count ? list[index] : null;

        public static T? GetOrNull<T>(this IList<T> list, int index) where T : class =>
            list.AsReadOnly().GetOrNull(index);

        /// <summary>
        /// Temper's join, a walk.
        /// </summary>
        public static string Join<T>(
            IReadOnlyList<T> list,
            string separator,
            Func<T, string> stringify
        )
        {
            var result = new StringBuilder();
            for (int i = 0; i < list.Count; i += 1)
            {
                if (i > 0)
                {
                    result.Append(separator);
                }
                result.Append(stringify(list[i]));
            }
            return result.ToString();
        }

        public static string Join<T>(IList<T> list, string separator, Func<T, string> stringify) =>
            Join(list.AsReadOnly(), separator, stringify);

        /// <summary>
        /// Reduces from <paramref name="index"/>, a walk, none past the
        /// end. A negative index panics as reading there does.
        /// </summary>
        public static TOut ReduceFromIndex<T, TOut>(
            IReadOnlyList<T> list,
            TOut initial,
            int index,
            Func<TOut, T, TOut> accumulate
        )
        {
            if (index < 0)
            {
                Core.IndexOutOfBounds(index, list.Count);
            }
            TOut result = initial;
            for (int i = index; i < list.Count; i += 1)
            {
                result = accumulate(result, list[i]);
            }
            return result;
        }

        public static T RemoveLast<T>(this IList<T> list)
        {
            if (list.Count == 0)
            {
                Core.IndexOutOfBounds(-1, 0);
            }
            T last = list[list.Count - 1];
            list.RemoveAt(list.Count - 1);
            return last;
        }

        public static void Reverse<T>(this IList<T> list)
        {
            if (list is List<T> concreteList)
            {
                concreteList.Reverse();
            }
            else
            {
                int count = list.Count;
                for (int i = 0; i < count / 2; i += 1)
                {
                    T temp = list[i];
                    list[i] = list[count - i - 1];
                    list[count - i - 1] = temp;
                }
            }
        }

        public static IReadOnlyList<T> Slice<T>(
            this IReadOnlyList<T> list,
            int start,
            int endExclusive
        )
        {
            start = start.Clamp(0, list.Count);
            endExclusive = endExclusive.Clamp(start, list.Count);
            // Don't use Linq's Skip because not sure it's constant time.
            var builder = new List<T>();
            for (int i = start; i < endExclusive; i += 1)
            {
                builder.Add(list[i]);
            }
            return new ReadOnlyCollection<T>(builder);
        }

        public static IReadOnlyList<T> Slice<T>(this IList<T> list, int start, int endExclusive) =>
            list.AsReadOnly().Slice(start, endExclusive);

        /// <summary>
        /// Sorts stably. A comparison that changes the list's length
        /// panics, as <c>panic()</c> does, rather than losing what it
        /// added.
        /// </summary>
        public static void Sort<T>(this IList<T> list, Comparison<T> compare)
        {
            // TODO Implement stable in place sorting on IList<T>.
            // For now, this is still stable, but unhappily, it allocates.
            // Cache ordered result.
            int count = list.Count;
            var sorted = list.Sorted(compare);
            if (list.Count != count)
            {
                throw Core.Panic("ListBuilder changed length during sort");
            }
            // If this is a plain List<T>, Clear promises to retain Capacity.
            list.Clear();
            AddAllAtBack(list, sorted);
        }

        public static IReadOnlyList<T> Sorted<T>(
            this IList<T> list,
            Comparison<T> compare
        )
        {
            return list.AsReadOnly().Sorted(compare);
        }

        public static IReadOnlyList<T> Sorted<T>(
            this List<T> list,
            Comparison<T> compare
        )
        {
            return ((IReadOnlyList<T>)list).Sorted(compare);
        }

        public static IReadOnlyList<T> Sorted<T>(
            this IReadOnlyList<T> list,
            Comparison<T> compare
        )
        {
            // .NET wraps what a comparison throws in an
            // InvalidOperationException, so what `compare` threw, an error
            // or a panic, is thrown as it was.
            Exception thrown = null;
            int Compare(T a, T b)
            {
                try
                {
                    return compare(a, b);
                }
                catch (Exception e)
                {
                    thrown = e;
                    throw;
                }
            }
            try
            {
                return list.OrderBy(it => it, ((Comparison<T>)Compare).ToComparer()).ToList();
            }
            catch (InvalidOperationException) when (thrown != null)
            {
                System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(thrown).Throw();
                throw;
            }
        }

        public static IReadOnlyList<T> Splice<T>(
            this IList<T> list,
            int? index = null,
            int? removeCount = null,
            IEnumerable<T> newValues = null
        )
        {
            // Find defaults & bounds.
            int ind = (index ?? 0).Clamp(0, list.Count);
            int count = (removeCount ?? list.Count).Clamp(0, list.Count);
            // Given the list itself, its values as they were go in.
            var values = ReferenceEquals(newValues, list)
                ? list.ToList()
                : newValues ?? Enumerable.Empty<T>();
            int endExclusive = (ind + count).Clamp(0, list.Count);
            count = endExclusive - ind;
            // Get result.
            var result = list.Slice(ind, endExclusive);
            // Remove result range.
            if (count > 0)
            {
                if (list is List<T> concreteList)
                {
                    concreteList.RemoveRange(ind, count);
                }
                else
                {
                    // Remove in reverse order in case it's less work.
                    for (int i = endExclusive - 1; i >= ind; i -= 1)
                    {
                        list.RemoveAt(i);
                    }
                }
            }
            // Insert new values.
            list.AddAll(values, ind);
            // Done.
            return result;
        }

        internal static IComparer<T> ToComparer<T>(this Comparison<T> compare)
        {
            return Comparer<T>.Create(compare);
        }

        /// <summary>
        /// Always ensures converting to an immutable list. If collection is
        /// already an ImmutableList, doesn't create a new one.
        /// </summary>
        public static IReadOnlyList<T> ToReadOnlyList<T>(this IEnumerable<T> collection) =>
            collection.ToImmutableList();
    }
}

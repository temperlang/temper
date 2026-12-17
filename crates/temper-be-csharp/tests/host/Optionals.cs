// Host code using the generated `NullableGenerics` library's nested
// nullables, for `functional.rs`'s `runs`: any `X?` inside a type
// argument or function type is `TemperLang.Core.Optional<X>`, so hosts
// pass plain values, `null`, `Optional.None`, and views of their own
// lists and dictionaries. It prints a line per check, which the test
// compares with what it expects. csc compiles it with nullable reference
// types and warnings as errors.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using NullableGenerics;
using TemperLang.Core;

static class Optionals
{
    static void Main()
    {
        Core.InitSimpleLogging();
        // Its top-level code logs first.
        RuntimeHelpers.RunClassConstructor(typeof(NullableGenericsGlobal).TypeHandle);

        // Plain values and null convert; `Optional.None` fits any `T`.
        Optional<int> five = 5;
        Optional<string> a = "a";
        Optional<string> nothing = null;
        string? missing = null;
        Optional<string> fromNull = missing;
        Optional<int> none = Optional.None;
        Optional<int> picked = DateTime.Now.Year > 0 ? Optional.Some(2) : Optional.None;
        Console.WriteLine(
            $"values {five.Value} {a.Value} {nothing.HasValue} {fromNull.HasValue} {none.HasValue} {picked}");

        // Reading one back.
        int? fiveOrNull = five.OrNull();
        string? aOrNull = a.OrNull();
        int? noneOrNull = none.OrNull();
        bool got = five.TryGet(out int gotten);
        Console.WriteLine(
            $"reads {five.Or(0)} {none.Or(-1)} {fiveOrNull} {aOrNull} {noneOrNull == null} {got} {gotten} {none.TryGet(out _)} {Optional.Of<int>(null).HasValue} {Optional.Of(missing).HasValue}");

        // None's value throws, as `Nullable<T>`'s does; `Some` takes no
        // null.
        string thrown = "";
        try
        {
            _ = none.Value;
        }
        catch (InvalidOperationException)
        {
            thrown += "value ";
        }
        try
        {
            Optional.Some<string>(null!);
        }
        catch (ArgumentNullException)
        {
            thrown += "some";
        }
        Console.WriteLine($"throws {thrown} {none.Equals(Optional<int>.None)} {five.Equals(Optional.Some(5))} {five}");

        // A host's lists as `List<Int?>` and `List<String?>`, through
        // views; a `List<int?>`'s view is a builder too, whose additions
        // reach the host's list.
        var ints = new List<int?> { null, 2 };
        var strs = new string?[] { "a", null };
        int first = NullableGenericsGlobal.Pick(1, ints.AsOptionals());
        string firstStr = NullableGenericsGlobal.Pick("b", strs.AsOptionals());
        IReadOnlyList<int> compacted = NullableGenericsGlobal.Compact(ints.AsOptionals());
        NullableGenericsGlobal.Fill(ints.AsOptionals());
        ints.Add(8);
        IReadOnlyList<int?> all = new Box<int>(4).All().AsNullables();
        IReadOnlyList<string?> allStrs = new Box<string>("s").All().AsNullables();
        Console.WriteLine(
            $"lists {first} {firstStr} {string.Join(",", compacted)} {string.Join(",", ints.Select(i => i?.ToString() ?? "null"))} {NullableGenericsGlobal.Compact(ints.AsOptionals()).Count} {all[0]} {all[1] == null} {allStrs[0]} {allStrs[1] == null}");

        // Function types and pairs.
        int mapped = NullableGenericsGlobal.TryMap(3, i => i > 2 ? Optional.None : i * 2);
        int kept = NullableGenericsGlobal.TryMap(2, i => i * 2);
        KeyValuePair<int, Optional<string>> pair = NullableGenericsGlobal.PairUp(1, "x");
        Console.WriteLine($"functions {mapped} {kept} {pair.Key} {pair.Value.OrNull()}");

        // A dictionary's values, through a view, which follows the host's
        // later changes; and back.
        var counts = new Dictionary<string, int?> { ["a"] = null, ["b"] = 3 };
        IReadOnlyDictionary<string, Optional<int>> view = counts.AsOptionals();
        int before = NullableGenericsGlobal.Total(view);
        counts["c"] = 4;
        IReadOnlyDictionary<string, int?> back = view.AsNullables();
        Console.WriteLine($"maps {before} {NullableGenericsGlobal.Total(view)} {view.Count} {back["a"] == null} {back["c"]}");

        // An interface with a `T?` in a type argument, implemented by the
        // host.
        IPile<int> stack = new HostPile();
        Console.WriteLine($"pile {stack.All().Count} {stack.All()[0]}");
    }

    sealed class HostPile : IPile<int>
    {
        public IReadOnlyList<Optional<int>> All() => new[] { Optional.Some(1), Optional.None };
    }
}

// Host code using the generated `NullableGenerics` library's nested
// nullables, for `functional.rs`'s `runs`: any `X?` inside a type
// argument is `TemperLang.Core.Optional<X>`, so hosts pass plain values,
// `null`, `Optional.None`, and views of their own lists and dictionaries.
// It checks what's C#'s own, `Optional<T>`'s members, views, and
// conversions; `Interop.cs` uses the library as every backend's host test
// does, callbacks and all. It prints a line per check, which the test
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

        // Equality is symmetric, an optional equal only to another, and
        // none shows as empty, as a null `int?` does.
        object boxed = five;
        Console.WriteLine(
            $"equals {boxed.Equals(Optional.Some(5))} {boxed.Equals(5)} {5.Equals(boxed)} {((object)none).Equals(null)} [{none}] [{(int?)null}]");

        // As an `object`, none is null and a value is itself, unboxed.
        Console.WriteLine(
            $"objects {none.ToObject() == null} {five.ToObject()} {Optional.Up<string, object>(a).Value}");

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

        // A value converted if it's there, as generated code converts a
        // function value between generic code's view and the host's; a
        // null result is none.
        Func<int, Optional<int>> made = NullableGenericsGlobal.Maker(7, true);
        Optional<Func<int, Optional<int>>> generic = Optional.Some(made);
        Func<int, int?>? native = generic.Convert<Func<int, int?>>(f => i => f(i).OrNull()).OrNull();
        Optional<int> doubled = five.Convert(i => i * 2);
        Optional<string> noString = none.Convert(i => i.ToString());
        Console.WriteLine(
            $"convert {native!(1)} {doubled} {noString.HasValue} {five.Convert<string?>(i => null).HasValue}");

        // A dictionary's values, through a view, which follows the host's
        // later changes; and back.
        var counts = new Dictionary<string, int?> { ["a"] = null, ["b"] = 3 };
        IReadOnlyDictionary<string, Optional<int>> view = counts.AsOptionals();
        int before = NullableGenericsGlobal.Total(view);
        counts["c"] = 4;
        IReadOnlyDictionary<string, int?> back = view.AsNullables();
        Console.WriteLine($"maps {before} {NullableGenericsGlobal.Total(view)} {view.Count} {back["a"] == null} {back["c"]}");
    }
}

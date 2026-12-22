// Host code using the generated `AsyncTurns` library the standard way,
// for `functional.rs`'s `runs`: it prints a line per check, which the test
// compares with what it expects; then it uses `NullableGenerics` as every
// backend's host test does. csc compiles it with nullable reference types
// and warnings as errors.

using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
using AsyncTurns;
using NullableGenerics;
using TemperLang.Core;
// The tests' assembly has a namespace `Async` too.
using TemperAsync = TemperLang.Core.Async;

static class Interop
{
    static async Task Main()
    {
        Core.InitSimpleLogging();
        TemperAsync.BeginTopLevel();
        try
        {
            // Its top-level code logs, and starts its async blocks.
            RuntimeHelpers.RunClassConstructor(typeof(AsyncTurnsGlobal).TypeHandle);
        }
        finally
        {
            TemperAsync.EndTopLevel();
        }
        TemperAsync.WaitUntilSafeToExit();

        // `await` takes a generated promise: it's a `Task`. Host code
        // resumes outside any turn.
        int value = await AsyncTurnsGlobal.Later(1);
        Console.WriteLine($"await {value}, in a turn {TemperAsync.InTurn}");

        // With a runner of the host's, steps run where it says.
        int steps = 0;
        TemperAsync.SetAsyncRunner(step => Task.Run(() =>
        {
            Interlocked.Increment(ref steps);
            step();
        }));
        try
        {
            value = await AsyncTurnsGlobal.Later(3);
        }
        finally
        {
            TemperAsync.SetAsyncRunner(null);
        }
        Console.WriteLine($"runner {value} {steps > 0}");

        // Blocking inside a turn, before the promise settles, throws.
        TemperAsync.BeginTopLevel();
        try
        {
            TemperAsync.GetPromiseResult(AsyncTurnsGlobal.Later(4));
            Console.WriteLine("in a turn: returned");
        }
        catch (InvalidOperationException e)
        {
            Console.WriteLine($"in a turn: {e.Message.Contains("would deadlock")}");
        }
        finally
        {
            TemperAsync.EndTopLevel();
        }

        // `foreach` steps a generator. Its callback's type, a library's
        // fun interface, is its signature's `Action`.
        var seen = new List<int>();
        Action<int> each = seen.Add;
        foreach (var _ in AsyncTurnsGlobal.Ticks(3, each))
        {
            // Each step reports through the callback.
        }
        Console.WriteLine($"foreach {string.Join(",", seen)}");

        // A core role name, `Predicate`, is a `Func` too.
        Func<int, bool> big = i => i > 1;
        var bigOnes = AsyncTurnsGlobal.Passing(new List<int> { 1, 2, 3 }, big);
        var twos = AsyncTurnsGlobal.Passing(new List<int> { 1, 2, 3 }, i => i == 2);
        Console.WriteLine($"passing {string.Join(",", bigOnes)} {string.Join(",", twos)}");

        // `Comparator<Int>` is a `Comparison<int>`; a `@fun` interface past
        // `Func`'s 16 parameters is a delegate of its name, which a lambda
        // converts to, and which host code calls too; a role Temper makes
        // is a `Func` host code calls.
        Comparison<int> down = (a, b) => b.CompareTo(a);
        Wide ends = (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) => a1 + a17;
        var summed = AsyncTurnsGlobal.WideSum(1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1);
        Func<int, bool> aboveOne = AsyncTurnsGlobal.Above(1);
        var ordered = AsyncTurnsGlobal.OrderedBy(new List<int> { 2, 3, 1 }, down);
        var tagged = AsyncTurnsGlobal.MappedAll(new List<int> { 1, 2 }, i => $"#{i}");
        var kept = AsyncTurnsGlobal.KeptOr(new List<int> { 1, 2, 3 }, null);
        Console.WriteLine($"shapes {string.Join(",", ordered)} {string.Join(",", tagged)} {kept.Count} {AsyncTurnsGlobal.WideApplied(ends)} {summed} {aboveOne(2)}");

        // An `orelse` around a callback that may bubble also catches what
        // the host's function throws, as its own failure (RFC 667's F10
        // `host-function-types`).
        var guarded = AsyncTurnsGlobal.Guarded(n => n * 3, 2);
        var failed = AsyncTurnsGlobal.Guarded(n => throw new InvalidOperationException("host"), 2);
        Console.WriteLine($"guarded {guarded} {failed}");

        // A generator stepped again after a failed step is done.
        using IEnumerator<Tuple<object?>> g = AsyncTurnsGlobal.Ticks(3, i =>
        {
            if (i == 1)
            {
                throw new ArgumentException("boom");
            }
        }).GetEnumerator();
        g.MoveNext();
        try
        {
            g.MoveNext();
        }
        catch (ArgumentException)
        {
            Console.WriteLine("failed step");
        }
        Console.WriteLine($"then done {!g.MoveNext()}");

        // `foreach` takes a lazy generator's values, and stops early.
        var fib = new List<int>();
        foreach (int n in AsyncTurnsGlobal.Fibonacci())
        {
            if (fib.Count == 8)
            {
                break;
            }
            fib.Add(n);
        }
        Console.WriteLine($"fibonacci {string.Join(",", fib)}");
        var path = new List<int>();
        foreach (int n in AsyncTurnsGlobal.Collatz(7))
        {
            path.Add(n);
        }
        Console.WriteLine($"collatz {string.Join(",", path)}");
        TemperAsync.WaitUntilSafeToExit();

        Nullables();
    }

    static string Shown<T>(IEnumerable<Optional<T>> ls) =>
        string.Join(",", ls.Select(x => x.HasValue ? $"{x.Value}" : "null"));

    static string Lower(bool b) => b ? "true" : "false";

    static int? Halve(int i) => i % 2 == 0 ? i / 2 : null;

    // `NullableGenerics`, as every backend's host test uses it
    // (`host_nullables_expected` in the testkit): a function type's or a
    // `@fun` interface's own `X?` is C#'s own, as a parameter's is, and a
    // function a `Func`; any `X?` inside a type argument, generic code's
    // `T?` too, is `Optional<X>` (`Optionals.cs` checks its members and
    // views of a host's collections).
    static void Nullables()
    {
        // Its top-level code logs.
        RuntimeHelpers.RunClassConstructor(typeof(NullableGenericsGlobal).TypeHandle);

        // A host's lists with nones, and a list of them read back.
        var ints = new Optional<int>[] { Optional.None, 2 };
        var strs = new Optional<string>[] { "a", null };
        Console.WriteLine(
            $"lists {NullableGenericsGlobal.Pick(1, ints)} {NullableGenericsGlobal.Pick("b", strs)} {NullableGenericsGlobal.Compact(ints).Count} {Shown(new Box<int>(4).All())} {Shown(new Box<string>("s").All())}");

        // A host's list, which `Fill` adds a none to.
        var built = new List<Optional<int>> { 1 };
        NullableGenericsGlobal.Fill(built);
        Console.WriteLine($"builder {Shown(built)}");

        // A host's dictionary with a none, and a pair's read back.
        var counts = new Dictionary<string, Optional<int>> { ["a"] = Optional.None, ["b"] = 3 };
        KeyValuePair<int, Optional<string>> pair = NullableGenericsGlobal.PairUp(1, "x");
        Console.WriteLine($"maps {NullableGenericsGlobal.Total(counts)} {pair.Key} {pair.Value.OrNull()}");

        // A generic function type's `T?` is `Optional<T>`, given and got.
        Func<int, Optional<int>> doubleSmall = i => i > 2 ? Optional.None : i * 2;
        Func<int, Optional<int>> keeps = NullableGenericsGlobal.Maker(7, true);
        Func<int, Optional<int>> drops = NullableGenericsGlobal.Maker(7, false);
        Console.WriteLine(
            $"generic {NullableGenericsGlobal.TryMap(3, doubleSmall)} {NullableGenericsGlobal.TryMap(2, doubleSmall)} {keeps(1).OrNull()} {Shown(new[] { drops(1) })}");

        // A `@fun` interface's own `Int?` is C#'s `int?`, as a core role's
        // is.
        Func<int, int?> halves = Halve;
        Console.WriteLine(
            $"callbacks {NullableGenericsGlobal.ApplyOr(4, halves)} {NullableGenericsGlobal.ApplyOr(3, i => i % 2 == 0 ? i / 2 : null)} {NullableGenericsGlobal.MapIntOr(6, Halve)} {NullableGenericsGlobal.MapIntOr(5, halves)}");

        // A nullable function value is a nullable `Func`.
        Func<int, int?>? made = NullableGenericsGlobal.MakeMaybe(1);
        Console.WriteLine(
            $"nullable functions {NullableGenericsGlobal.CallOr(null, 8)} {NullableGenericsGlobal.CallOr(halves, 8)} {NullableGenericsGlobal.CallOr(Halve, 5)} {made?.Invoke(6)} {Lower(NullableGenericsGlobal.MakeMaybe(0) == null)}");

        // Lists of callbacks, a `@fun` interface's own and a generic one's.
        var callbacks = new List<Func<int, int?>> { Halve, i => null };
        var mixers = new List<Func<Optional<string>, int?>> { s => s.HasValue ? 1 : null };
        Console.WriteLine(
            $"callback lists {NullableGenericsGlobal.ApplyAll(4, callbacks)} {NullableGenericsGlobal.ApplyMixed<string>("a", mixers)} {NullableGenericsGlobal.ApplyMixed<string>(null, mixers)}");

        Console.WriteLine($"pile {NullableGenericsGlobal.Present(new HostPile())}");

        // A nullable formal's `V` is `Optional<V>`, so `V` binds the type
        // without `?`: a `Cell<String?>` is a `Cell<string>`, never an
        // option of an option.
        Optional<string> either = NullableGenericsGlobal.EitherOr<string>(null, "b");
        Optional<string> neither = NullableGenericsGlobal.EitherOr<string>(Optional.None, null);
        var cell = new Cell<string>(null);
        Optional<string> wasHeld = cell.Held;
        cell.Held = "c";
        Console.WriteLine(
            $"nullable formals {either.OrNull()} {NullableGenericsGlobal.EitherOr<string>("a", "b").OrNull()} {Shown(new[] { neither, wasHeld })} {cell.Held.OrNull()}");

        // A `List<Int>` is `int`s, which can't be null, so no host passes
        // one.
        Console.WriteLine(
            $"checks {Lower(NullableGenericsGlobal.FirstIsNull(new[] { 2 }))} {Lower(NullableGenericsGlobal.AnyNull(new[] { 2 }))}");
    }

    // A host's implementation of an interface with a `T?` in a type
    // argument.
    sealed class HostPile : IPile<int>
    {
        public IReadOnlyList<Optional<int>> All() => new[] { Optional.Some(1), Optional.None };
    }
}

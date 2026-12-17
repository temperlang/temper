// Host code using the generated `AsyncTurns` library the standard way,
// for `functional.rs`'s `runs`: it prints a line per check, which the test
// compares with what it expects. csc compiles it with nullable reference
// types and warnings as errors.

using System;
using System.Collections.Generic;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Threading.Tasks;
using AsyncTurns;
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

        // An `orelse` around a callback that may fail catches what the
        // host's function throws where it's the error the callback's
        // interface declares (`Odd`, from `Halve`), as its own failure
        // (RFC 667's F10 `host-function-types`); a host's own exception
        // would pass it.
        var guarded = AsyncTurnsGlobal.Guarded(n => n * 3, 2);
        var failed = AsyncTurnsGlobal.Guarded(n => AsyncTurnsGlobal.Halve(3), 2);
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

        // A declared error is an exception of its own class.
        try
        {
            Console.WriteLine($"halve returned {AsyncTurnsGlobal.Halve(3)}");
        }
        catch (Odd)
        {
            Console.WriteLine($"halve {AsyncTurnsGlobal.Halve(8)} caught");
        }
        TemperAsync.WaitUntilSafeToExit();
    }
}

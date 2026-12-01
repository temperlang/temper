using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace ErrorJumps;

public static class ErrorJumpsGlobal
{
    internal static readonly ILoggingConsole console;

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    public static int Lookup(string key)
    {
        if (key == "a")
        {
            return 1;
        }
        throw new NotFound(key);
    }

    public static string Scan(IReadOnlyList<string> keys)
    {
        string @out = "";
        {
            int length = keys.Count;
            int i = 0;
            while (i < length)
            {
                string k = Listed.Get(keys, i);
                i = i + 1;
                try
                {
                    if (k == "stop")
                    {
                        break;
                    }
                    @out = @out + Lookup(k).ToString(CultureInfo.InvariantCulture);
                }
                catch (NotFound e)
                {
                    @out = @out + "!" + e.Key;
                }
            }
        }
        return @out;
    }

    /// <exception cref="TooBig">Where it fails with TooBig.</exception>
    internal static int Checked(int n)
    {
        if (n > 2)
        {
            throw new TooBig(n);
        }
        return n;
    }

    internal static IEnumerable<int> Generated(Func<IEnumerable<int>> make)
    {
        return make();
    }

    internal static Task<int> Resolved(int n)
    {
        TaskCompletionSource<int> b = new TaskCompletionSource<int>();
        global::TemperLang.Core.Async.CompletePromise(b, n);
        return b.Task;
    }

    internal static Task<int> Broken()
    {
        TaskCompletionSource<int> b = new TaskCompletionSource<int>();
        global::TemperLang.Core.Async.BreakPromise(b);
        return b.Task;
    }

    static ErrorJumpsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorJumps");
        console.Log(Scan(Listed.CreateReadOnlyList<string>("a", "x", "stop", "a")));
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            TooBig? e = null;
            int t = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        i = 1;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        if (i < 5)
                        {
                            caseIndex = 2;
                        }
                        else
                        {
                            caseIndex = -1;
                        }
                    }
                    else if (caseIndexLocal == 2)
                    {
                        caseIndex = 5;
                        return new ValueResult<int>(i * 10);
                    }
                    else if (caseIndexLocal == 3)
                    {
                        caseIndex = 4;
                        return new ValueResult<int>(-e!.N);
                    }
                    else if (caseIndexLocal == 4)
                    {
                        i = i + 1;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 5)
                    {
                        try
                        {
                            t = Checked(i);
                        }
                        catch (TooBig failure)
                        {
                            e = failure;
                            caseIndex = 3;
                            continue;
                        }
                        caseIndex = 4;
                        return new ValueResult<int>(t);
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        IEnumerable<int> caught = Generated(fn);
        IList<string> taken = new List<string>();
        while (true)
        {
            IGeneratorResult<int> r;
            bool failed = false;
            IGeneratorResult<int>? held = null;
            try
            {
                held = Core.GeneratorNext(caught);
            }
            catch (BrokenGenerator)
            {
                failed = true;
            }
            if (failed)
            {
                break;
            }
            else
            {
                r = held!;
            }
            if (r is ValueResult<int>)
            {
                taken.Add(((ValueResult<int>)r).Value.ToString(CultureInfo.InvariantCulture));
            }
            else
            {
                break;
            }
        }
        console.Log(Listed.Join(taken, " ", (string s) => s));
        IEnumerable<int> fn3()
        {
            int caseIndex = 0;
            TooBig? caught = null;
            TooBig? e2 = null;
            TooBig? e = null;
            int t = 0;
            int t2 = 0;
            int t3 = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        caseIndex = 4;
                        return new ValueResult<int>(1);
                    }
                    else if (caseIndexLocal == 1)
                    {
                        throw Core.WithCause(new BrokenGenerator(), caught!);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        caseIndex = 3;
                        return new ValueResult<int>(e2!.N * 100);
                    }
                    else if (caseIndexLocal == 3)
                    {
                        try
                        {
                            t3 = Checked(7);
                        }
                        catch (TooBig failure)
                        {
                            caught = failure;
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = -1;
                        return new ValueResult<int>(t3);
                    }
                    else if (caseIndexLocal == 4)
                    {
                        try
                        {
                            t = Checked(5);
                        }
                        catch (TooBig failure)
                        {
                            e = failure;
                            caseIndex = 5;
                            continue;
                        }
                        caseIndex = 6;
                        return new ValueResult<int>(t);
                    }
                    else if (caseIndexLocal == 5)
                    {
                        caseIndex = 7;
                        return new ValueResult<int>(-e!.N);
                    }
                    else if (caseIndexLocal == 6)
                    {
                        caseIndex = 3;
                        return new ValueResult<int>(99);
                    }
                    else if (caseIndexLocal == 7)
                    {
                        try
                        {
                            t2 = Checked(e!.N + 1);
                        }
                        catch (TooBig failure)
                        {
                            e2 = failure;
                            caseIndex = 2;
                            continue;
                        }
                        caseIndex = 6;
                        return new ValueResult<int>(t2);
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        IEnumerable<int> nested = Generated(fn3);
        IList<string> got = new List<string>();
        while (true)
        {
            IGeneratorResult<int> r2;
            bool failed2 = false;
            BrokenGenerator? caught2 = null;
            IGeneratorResult<int>? held2 = null;
            try
            {
                held2 = Core.GeneratorNext(nested);
            }
            catch (BrokenGenerator failure)
            {
                caught2 = failure;
                failed2 = true;
            }
            if (failed2)
            {
                BrokenGenerator e = caught2!;
                string? subject;
                Exception? subject2 = Core.Cause(e);
                subject = subject2 == null ? null : subject2.Message;
                got.Add("broken by " + (subject == null ? "nothing" : subject));
                break;
            }
            else
            {
                r2 = held2!;
            }
            if (r2 is ValueResult<int>)
            {
                got.Add(((ValueResult<int>)r2).Value.ToString(CultureInfo.InvariantCulture));
            }
            else
            {
                break;
            }
        }
        console.Log(Listed.Join(got, " ", (string s) => s));
        IEnumerable<Tuple<object?>> fn5()
        {
            int caseIndex = 0;
            int a = 0;
            int b = 0;
            int inner = 0;
            int d = 0;
            int x = 0;
            string c = "";
            int i = 0;
            int got = 0;
            int n = 0;
            TooBig? e = null;
            int t = 0;
            Task<int>? awaited = null;
            int t2 = 0;
            Task<int>? awaited2 = null;
            TooBig? e2 = null;
            Task<int>? awaited3 = null;
            Task<int>? awaited4 = null;
            int t3 = 0;
            Task<int>? awaited5 = null;
            Task<int>? awaited6 = null;
            int t4 = 0;
            Task<int>? awaited7 = null;
            TooBig? e3 = null;
            Task<int>? awaited8 = null;
            Task<int>? awaited9 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        awaited = Resolved(3);
                        caseIndex = 5;
                        global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 1)
                    {
                        awaited2 = Resolved(100);
                        caseIndex = 8;
                        global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 2)
                    {
                        awaited3 = Broken();
                        caseIndex = 13;
                        global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 3)
                    {
                        t = 0;
                        caseIndex = 4;
                    }
                    else if (caseIndexLocal == 4)
                    {
                        try
                        {
                            a = Checked(t);
                        }
                        catch (TooBig failure)
                        {
                            e = failure;
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 5)
                    {
                        try
                        {
                            t = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 3;
                            continue;
                        }
                        caseIndex = 4;
                    }
                    else if (caseIndexLocal == 6)
                    {
                        t2 = 0;
                        caseIndex = 7;
                    }
                    else if (caseIndexLocal == 7)
                    {
                        a = t2 + e!.N;
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 8)
                    {
                        try
                        {
                            t2 = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 6;
                            continue;
                        }
                        caseIndex = 7;
                    }
                    else if (caseIndexLocal == 9)
                    {
                        b = -e2!.N;
                        caseIndex = 10;
                    }
                    else if (caseIndexLocal == 10)
                    {
                        awaited6 = Resolved(1);
                        caseIndex = 21;
                        global::TemperLang.Core.Async.AwakeUpon(awaited6!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 11)
                    {
                        awaited4 = Resolved(7);
                        caseIndex = 15;
                        global::TemperLang.Core.Async.AwakeUpon(awaited4!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 12)
                    {
                        awaited5 = Resolved(1);
                        caseIndex = 18;
                        global::TemperLang.Core.Async.AwakeUpon(awaited5!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 13)
                    {
                        try
                        {
                            inner = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 11;
                            continue;
                        }
                        caseIndex = 12;
                    }
                    else if (caseIndexLocal == 14)
                    {
                        inner = 0;
                        caseIndex = 12;
                    }
                    else if (caseIndexLocal == 15)
                    {
                        try
                        {
                            inner = global::TemperLang.Core.Async.GetPromiseResult(awaited4!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 14;
                            continue;
                        }
                        caseIndex = 12;
                    }
                    else if (caseIndexLocal == 16)
                    {
                        t3 = 0;
                        caseIndex = 17;
                    }
                    else if (caseIndexLocal == 17)
                    {
                        try
                        {
                            b = Checked(inner + t3);
                        }
                        catch (TooBig failure)
                        {
                            e2 = failure;
                            caseIndex = 9;
                            continue;
                        }
                        caseIndex = 10;
                    }
                    else if (caseIndexLocal == 18)
                    {
                        try
                        {
                            t3 = global::TemperLang.Core.Async.GetPromiseResult(awaited5!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 16;
                            continue;
                        }
                        caseIndex = 17;
                    }
                    else if (caseIndexLocal == 19)
                    {
                        d = -1;
                        caseIndex = 20;
                    }
                    else if (caseIndexLocal == 20)
                    {
                        c = "";
                        i = 1;
                        caseIndex = 23;
                    }
                    else if (caseIndexLocal == 21)
                    {
                        try
                        {
                            x = global::TemperLang.Core.Async.GetPromiseResult(awaited6!);
                            awaited7 = Broken();
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 19;
                            continue;
                        }
                        caseIndex = 22;
                        global::TemperLang.Core.Async.AwakeUpon(awaited7!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 22)
                    {
                        try
                        {
                            t4 = global::TemperLang.Core.Async.GetPromiseResult(awaited7!);
                            d = x + t4;
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 19;
                            continue;
                        }
                        caseIndex = 20;
                    }
                    else if (caseIndexLocal == 23)
                    {
                        if (i < 5)
                        {
                            caseIndex = 24;
                        }
                        else
                        {
                            caseIndex = 25;
                        }
                    }
                    else if (caseIndexLocal == 24)
                    {
                        awaited8 = Resolved(i);
                        caseIndex = 30;
                        global::TemperLang.Core.Async.AwakeUpon(awaited8!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 25)
                    {
                        console.Log(string.Create(CultureInfo.InvariantCulture, $"{a} {b} {d}{c}"));
                        return Core.Done<Tuple<object?>>();
                    }
                    else if (caseIndexLocal == 26)
                    {
                        awaited9 = Resolved(-e3!.N);
                        caseIndex = 36;
                        global::TemperLang.Core.Async.AwakeUpon(awaited9!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 27)
                    {
                        i = i + 1;
                        caseIndex = 23;
                    }
                    else if (caseIndexLocal == 28)
                    {
                        got = 0;
                        caseIndex = 29;
                    }
                    else if (caseIndexLocal == 29)
                    {
                        if (got == 2)
                        {
                            caseIndex = 31;
                        }
                        else
                        {
                            caseIndex = 32;
                        }
                    }
                    else if (caseIndexLocal == 30)
                    {
                        try
                        {
                            got = global::TemperLang.Core.Async.GetPromiseResult(awaited8!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 28;
                            continue;
                        }
                        caseIndex = 29;
                    }
                    else if (caseIndexLocal == 31)
                    {
                        i = i + 1;
                        caseIndex = 23;
                    }
                    else if (caseIndexLocal == 32)
                    {
                        if (got == 4)
                        {
                            caseIndex = 25;
                        }
                        else
                        {
                            caseIndex = 33;
                        }
                    }
                    else if (caseIndexLocal == 33)
                    {
                        try
                        {
                            c = c + " " + Checked(got).ToString(CultureInfo.InvariantCulture);
                        }
                        catch (TooBig failure)
                        {
                            e3 = failure;
                            caseIndex = 26;
                            continue;
                        }
                        caseIndex = 27;
                    }
                    else if (caseIndexLocal == 34)
                    {
                        n = 0;
                        caseIndex = 35;
                    }
                    else if (caseIndexLocal == 35)
                    {
                        c = c + " " + n.ToString(CultureInfo.InvariantCulture);
                        caseIndex = 27;
                    }
                    else if (caseIndexLocal == 36)
                    {
                        try
                        {
                            n = global::TemperLang.Core.Async.GetPromiseResult(awaited9!);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 34;
                            continue;
                        }
                        caseIndex = 35;
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn5);
    }
}

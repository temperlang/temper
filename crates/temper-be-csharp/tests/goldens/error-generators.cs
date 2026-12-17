using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace ErrorGenerators;

public static class ErrorGeneratorsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly TaskCompletionSource<int> ready;

    /// <param name="make"><c>IEnumerable&lt;T&gt; Supplier&lt;IEnumerable&lt;T&gt;&gt;()</c></param>
    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Supplier&lt;IEnumerable&lt;T&gt;&gt;()</c></param>
    internal static IEnumerable<T> Safely<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    internal static string Why(Exception e)
    {
        string mine = e is global::ErrorGenerators.TooBig ? "too big " + ((global::ErrorGenerators.TooBig)e).N.ToString(CultureInfo.InvariantCulture) : e.Message;
        Exception? cause = e.InnerException;
        if (cause == null)
        {
            return mine;
        }
        else
        {
            return mine + ": " + Why(cause);
        }
    }

    internal static string Take(IEnumerable<int> g, int n)
    {
        IList<string> taken = new List<string>();
        while (taken.Count < n)
        {
            IGeneratorResult<int> r;
            bool failed = false;
            BrokenGenerator? caught = null;
            IGeneratorResult<int>? held = null;
            try
            {
                held = Core.GeneratorNext(g);
            }
            catch (BrokenGenerator failure)
            {
                caught = failure;
                failed = true;
            }
            if (failed)
            {
                BrokenGenerator e = caught!;
                return Listed.Join(Listed.AsReadOnly(taken), " ", (string s) => s) + " " + Why(e);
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
                taken.Add("done");
                break;
            }
        }
        return Listed.Join(Listed.AsReadOnly(taken), " ", (string s2) => s2);
    }

    internal static IEnumerable<int> UpTo(int limit)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            global::ErrorGenerators.TooBig? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 1;
                            caseIndex = 2;
                            break;
                        case 1:
                            throw new BrokenGenerator(caught!);
                        case 2:
                            try
                            {
                                if (i > limit)
                                {
                                    throw new global::ErrorGenerators.TooBig(i);
                                }
                            }
                            catch (global::ErrorGenerators.TooBig failure)
                            {
                                caught = failure;
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 3;
                            return new ValueResult<int>(i);
                        case 3:
                            i = i + 1;
                            caseIndex = 2;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    /// <exception cref="global::ErrorGenerators.TooBig">Where it fails with global::ErrorGenerators.TooBig.</exception>
    internal static int Checked(int n, int limit)
    {
        if (n > limit)
        {
            throw new global::ErrorGenerators.TooBig(n);
        }
        return n;
    }

    internal static IEnumerable<int> Squares(int limit)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            global::ErrorGenerators.TooBig? caught = null;
            int t = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            {
                                caseIndex = 2;
                                int t1;
                                try
                                {
                                    t1 = Checked(50, limit);
                                }
                                catch (global::ErrorGenerators.TooBig)
                                {
                                    t1 = 0;
                                }
                                return new ValueResult<int>(t1);
                            }
                        case 1:
                            throw new BrokenGenerator(caught!);
                        case 2:
                            i = 1;
                            caseIndex = 3;
                            break;
                        case 3:
                            try
                            {
                                t = Checked(i * i, limit);
                            }
                            catch (global::ErrorGenerators.TooBig failure)
                            {
                                caught = failure;
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 4;
                            return new ValueResult<int>(t);
                        case 4:
                            i = i + 1;
                            caseIndex = 3;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    internal static IEnumerable<int> Count(int n)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 1;
                            caseIndex = 1;
                            break;
                        case 1:
                            if (i <= n)
                            {
                                caseIndex = 2;
                            }
                            else
                            {
                                caseIndex = -1;
                            }
                            break;
                        case 2:
                            caseIndex = 3;
                            return new ValueResult<int>(i);
                        case 3:
                            i = i + 1;
                            caseIndex = 1;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Safely((Func<IEnumerable<int>>)fn);
    }

    internal static string Shown(IGeneratorResult<int> r)
    {
        if (r is ValueResult<int>)
        {
            return ((ValueResult<int>)r).Value.ToString(CultureInfo.InvariantCulture);
        }
        else
        {
            return "done";
        }
    }

    internal static string FirstTwo(IEnumerable<int> g)
    {
        string a = Shown(Core.GeneratorNext(g));
        string b;
        try
        {
            b = Shown(Core.GeneratorNext(g));
        }
        catch (BrokenGenerator)
        {
            b = "failed";
        }
        return a + " " + b;
    }

    internal static IEnumerable<int> Doubled(IEnumerable<int> inner)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            IGeneratorResult<int>? r = null;
            BrokenGenerator? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            caseIndex = 2;
                            break;
                        case 1:
                            throw new BrokenGenerator(caught!);
                        case 2:
                            try
                            {
                                r = Core.GeneratorNext(inner);
                                if (r! is ValueResult<int>)
                                {
                                    caseIndex = 3;
                                }
                                else
                                {
                                    caseIndex = -1;
                                }
                            }
                            catch (BrokenGenerator failure)
                            {
                                caught = failure;
                                caseIndex = 1;
                                continue;
                            }
                            break;
                        case 3:
                            caseIndex = 2;
                            return new ValueResult<int>(((ValueResult<int>)r!).Value * 2);
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    /// <exception cref="global::ErrorGenerators.TooBig">Where it fails with global::ErrorGenerators.TooBig.</exception>
    internal static int TooBig(int n)
    {
        throw new global::ErrorGenerators.TooBig(n);
    }

    static ErrorGeneratorsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorGenerators");
        console.Log(Take(UpTo(3), 9));
        IEnumerable<int> one = UpTo(1);
        console.Log(Take(one, 9));
        console.Log(Take(one, 9));
        console.Log(Take(Squares(10), 9));
        console.Log(Take(Count(2), 9));
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                int caseIndexLocal = caseIndex;
                caseIndex = -1;
                switch (caseIndexLocal)
                {
                    case 0:
                        caseIndex = -1;
                        return new ValueResult<int>(5);
                    default:
                        return Core.Done<int>();
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        console.Log(Take(Generated((Func<IEnumerable<int>>)fn), 9));
        console.Log(FirstTwo(Count(1)));
        console.Log(Take(Doubled(UpTo(2)), 9));
        console.Log(Take(Doubled(Count(2)), 9));
        ready = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn2()
        {
            int caseIndex = 0;
            Late? e2 = null;
            global::ErrorGenerators.TooBig? e = null;
            Task<int>? awaited = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            try
                            {
                                TooBig(16);
                            }
                            catch (global::ErrorGenerators.TooBig failure)
                            {
                                e = failure;
                                caseIndex = 2;
                                continue;
                            }
                            caseIndex = -1;
                            break;
                        case 1:
                            console.Log("awaited: " + Why(e2!));
                            caseIndex = -1;
                            break;
                        case 2:
                            awaited = ready.Task;
                            caseIndex = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 3:
                            try
                            {
                                throw new Late(e!);
                            }
                            catch (Late failure)
                            {
                                e2 = failure;
                                caseIndex = 1;
                                continue;
                            }
                        case 4:
                            try
                            {
                                global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 3;
                                continue;
                            }
                            caseIndex = 3;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
        global::TemperLang.Core.Async.CompletePromise(ready, 1);
    }
}

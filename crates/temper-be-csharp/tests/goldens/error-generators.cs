using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace ErrorGenerators;

public static class ErrorGeneratorsGlobal
{
    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    internal static IEnumerable<T> Safely<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    internal static string Why(Exception e)
    {
        string mine = e is TooBig ? "too big " + ((TooBig)e).N.ToString(CultureInfo.InvariantCulture) : e.Message;
        Exception? cause = Core.Cause(e);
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
                return Listed.Join(taken, " ", (string s) => s) + " " + Why(e);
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
        return Listed.Join(taken, " ", (string s2) => s2);
    }

    internal static IEnumerable<int> UpTo(int limit)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            TooBig? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        i = 1;
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        throw Core.WithCause(new BrokenGenerator(), caught!);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        try
                        {
                            if (i > limit)
                            {
                                throw new TooBig(i);
                            }
                        }
                        catch (TooBig failure)
                        {
                            caught = failure;
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = 3;
                        return new ValueResult<int>(i);
                    }
                    else if (caseIndexLocal == 3)
                    {
                        i = i + 1;
                        caseIndex = 2;
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    /// <exception cref="TooBig">Where it fails with TooBig.</exception>
    internal static int Checked(int n, int limit)
    {
        if (n > limit)
        {
            throw new TooBig(n);
        }
        return n;
    }

    internal static IEnumerable<int> Squares(int limit)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            int i = 0;
            TooBig? caught = null;
            int t = 0;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        caseIndex = 2;
                        int t1;
                        try
                        {
                            t1 = Checked(50, limit);
                        }
                        catch (TooBig)
                        {
                            t1 = 0;
                        }
                        return new ValueResult<int>(t1);
                    }
                    else if (caseIndexLocal == 1)
                    {
                        throw Core.WithCause(new BrokenGenerator(), caught!);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        i = 1;
                        caseIndex = 3;
                    }
                    else if (caseIndexLocal == 3)
                    {
                        try
                        {
                            t = Checked(i * i, limit);
                        }
                        catch (TooBig failure)
                        {
                            caught = failure;
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = 4;
                        return new ValueResult<int>(t);
                    }
                    else if (caseIndexLocal == 4)
                    {
                        i = i + 1;
                        caseIndex = 3;
                    }
                    else
                    {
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
                    if (caseIndexLocal == 0)
                    {
                        i = 1;
                        caseIndex = 1;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        if (i <= n)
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
                        caseIndex = 3;
                        return new ValueResult<int>(i);
                    }
                    else if (caseIndexLocal == 3)
                    {
                        i = i + 1;
                        caseIndex = 1;
                    }
                    else
                    {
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
                    if (caseIndexLocal == 0)
                    {
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        throw Core.WithCause(new BrokenGenerator(), caught!);
                    }
                    else if (caseIndexLocal == 2)
                    {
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
                    }
                    else if (caseIndexLocal == 3)
                    {
                        caseIndex = 2;
                        return new ValueResult<int>(((ValueResult<int>)r!).Value * 2);
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated((Func<IEnumerable<int>>)fn);
    }

    static ErrorGeneratorsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorGenerators");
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
                if (caseIndexLocal == 0)
                {
                    caseIndex = -1;
                    return new ValueResult<int>(5);
                }
                else
                {
                    return Core.Done<int>();
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        console.Log(Take(Generated((Func<IEnumerable<int>>)fn), 9));
        console.Log(FirstTwo(Count(1)));
        console.Log(Take(Doubled(UpTo(2)), 9));
        console.Log(Take(Doubled(Count(2)), 9));
    }
}

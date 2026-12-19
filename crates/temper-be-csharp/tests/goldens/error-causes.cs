using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace ErrorCauses;

public static class ErrorCausesGlobal
{
    internal static readonly ILoggingConsole console;
    internal static global::ErrorCauses.First kept;
    internal static readonly global::ErrorCauses.First fresh;

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    public static int Lookup(string key)
    {
        if (key == "a")
        {
            return 1;
        }
        throw new NotFound(key);
    }

    /// <exception cref="global::ErrorCauses.Wrapped">Where it fails with global::ErrorCauses.Wrapped.</exception>
    public static int WrapLookup(string name)
    {
        try
        {
            return Lookup(name);
        }
        catch (NotFound failure)
        {
            throw new global::ErrorCauses.Wrapped("outer", new global::ErrorCauses.Wrapped("inner", null), failure);
        }
    }

    /// <exception cref="Retry">Where it fails with Retry.</exception>
    public static int Retried(string name, int n)
    {
        try
        {
            return Lookup(name);
        }
        catch (NotFound failure)
        {
            if (n > 1)
            {
                throw new Retry(name, n, failure);
            }
            throw new Retry(name, null, failure);
        }
    }

    internal static string FirstCause(string name)
    {
        try
        {
            return WrapLookup(name).ToString(CultureInfo.InvariantCulture);
        }
        catch (global::ErrorCauses.Wrapped e)
        {
            global::ErrorCauses.Wrapped? first = e.First;
            string inner = first != null && first.InnerException == null ? "none" : "some";
            string value = e.Label + " ";
            string? subject1;
            Exception? subject2 = e.InnerException;
            subject1 = subject2 == null ? null : subject2.Message;
            string @string1 = value + (subject1 == null ? "none" : subject1) + ", ";
            string? subject3 = first == null ? null : first.Label;
            return @string1 + (subject3 == null ? "-" : subject3) + " " + inner;
        }
    }

    internal static string RetryCause(string name, int n)
    {
        try
        {
            return Retried(name, n).ToString(CultureInfo.InvariantCulture);
        }
        catch (Retry e)
        {
            string @string2 = e.Reason + " " + e.Tries.ToString(CultureInfo.InvariantCulture) + " ";
            string? subject4;
            Exception? subject2 = e.InnerException;
            subject4 = subject2 == null ? null : subject2.Message;
            return @string2 + (subject4 == null ? "none" : subject4);
        }
    }

    /// <exception cref="global::ErrorCauses.First">Where it fails with global::ErrorCauses.First.</exception>
    internal static int First(int n)
    {
        throw new global::ErrorCauses.First(n);
    }

    /// <exception cref="global::ErrorCauses.Second">Where it fails with global::ErrorCauses.Second.</exception>
    internal static int Second()
    {
        throw new global::ErrorCauses.Second();
    }

    /// <exception cref="global::ErrorCauses.First">Where it fails with global::ErrorCauses.First.</exception>
    internal static int Again()
    {
        try
        {
            return First(1);
        }
        catch (global::ErrorCauses.First)
        {
            throw;
        }
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Wrapped()
    {
        try
        {
            return First(2);
        }
        catch (global::ErrorCauses.First e)
        {
            throw new global::ErrorCauses.Second(e);
        }
    }

    /// <exception cref="global::ErrorCauses.Second">Where it fails with global::ErrorCauses.Second.</exception>
    internal static int Called()
    {
        try
        {
            return First(3);
        }
        catch (global::ErrorCauses.First)
        {
            return Second();
        }
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Twice()
    {
        try
        {
            return Wrapped();
        }
        catch (ErrorCausesException)
        {
            throw;
        }
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Rewrapped()
    {
        try
        {
            return Wrapped();
        }
        catch (ErrorCausesException e)
        {
            throw new global::ErrorCauses.First(4, e);
        }
    }

    /// <exception cref="global::ErrorCauses.First">Where it fails with global::ErrorCauses.First.</exception>
    internal static int ThrownBefore()
    {
        try
        {
            return First(6);
        }
        catch (global::ErrorCauses.First)
        {
            throw Core.Rethrow(kept);
        }
    }

    /// <exception cref="global::ErrorCauses.First">Where it fails with global::ErrorCauses.First.</exception>
    internal static int MadeBefore(int n)
    {
        try
        {
            return First(n);
        }
        catch (global::ErrorCauses.First)
        {
            throw Core.Rethrow(fresh);
        }
    }

    internal static string Chain(Exception e)
    {
        Exception? c = e.InnerException;
        if (c == null)
        {
            return e.Message;
        }
        else
        {
            return e.Message + " <- " + Chain(c);
        }
    }

    internal static int Report(string name, Exception e)
    {
        console.Log(name + ": " + Chain(e));
        return 0;
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Looped(IReadOnlyList<int> ns)
    {
        try
        {
            return First(10);
        }
        catch (global::ErrorCauses.First e)
        {
            {
                int length = ns.Count;
                int i = 0;
                while (i < length)
                {
                    int n = Listed.Get(ns, i);
                    i = i + 1;
                    if (n > 12)
                    {
                        throw new global::ErrorCauses.First(n, e);
                    }
                }
            }
            return 0;
        }
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Nested()
    {
        try
        {
            return First(11);
        }
        catch (global::ErrorCauses.First)
        {
            try
            {
                return Second();
            }
            catch (global::ErrorCauses.Second f)
            {
                throw new global::ErrorCauses.First(12, f);
            }
        }
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int After()
    {
        try
        {
            return First(13);
        }
        catch (global::ErrorCauses.First e)
        {
            try
            {
                Second();
            }
            catch (global::ErrorCauses.Second)
            {
            }
            throw new global::ErrorCauses.Second(e);
        }
    }

    /// <param name="f"><c>int Supplier&lt;int&gt;()</c></param>
    /// <exception cref="global::ErrorCauses.Second">Where it fails with global::ErrorCauses.Second.</exception>
    internal static int Calling(Func<int> f)
    {
        return f();
    }

    /// <exception cref="ErrorCausesException">Where it fails with ErrorCausesException.</exception>
    internal static int Literal()
    {
        try
        {
            return First(14);
        }
        catch (global::ErrorCauses.First)
        {
            int fn()
            {
                throw new global::ErrorCauses.Second();
            }
            return Calling(fn);
        }
    }

    /// <param name="make"><c>IEnumerable&lt;int&gt; Supplier&lt;IEnumerable&lt;int&gt;&gt;()</c></param>
    internal static IEnumerable<int> Made(Func<IEnumerable<int>> make)
    {
        return make();
    }

    static ErrorCausesGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorCauses");
        console.Log(FirstCause("x"));
        console.Log(RetryCause("y", 1) + "; " + RetryCause("z", 3));
        kept = new global::ErrorCauses.First(0);
        try
        {
            First(5);
        }
        catch (global::ErrorCauses.First e)
        {
            kept = e;
        }
        fresh = new global::ErrorCauses.First(7);
        try
        {
            Again();
        }
        catch (global::ErrorCauses.First e2)
        {
            Report("again", e2);
        }
        try
        {
            Wrapped();
        }
        catch (ErrorCausesException e3)
        {
            Report("wrapped", e3);
        }
        try
        {
            Called();
        }
        catch (global::ErrorCauses.Second e4)
        {
            Report("called", e4);
        }
        try
        {
            Twice();
        }
        catch (ErrorCausesException e5)
        {
            Report("twice", e5);
        }
        try
        {
            Rewrapped();
        }
        catch (ErrorCausesException e6)
        {
            Report("rewrapped", e6);
        }
        try
        {
            ThrownBefore();
        }
        catch (global::ErrorCauses.First e7)
        {
            Report("thrown before", e7);
        }
        try
        {
            MadeBefore(8);
        }
        catch (global::ErrorCauses.First e8)
        {
            Report("made before", e8);
        }
        try
        {
            MadeBefore(9);
        }
        catch (global::ErrorCauses.First e9)
        {
            Report("made before", e9);
        }
        try
        {
            Looped(Listed.CreateReadOnlyList<int>(15));
        }
        catch (ErrorCausesException e10)
        {
            Report("looped", e10);
        }
        try
        {
            Nested();
        }
        catch (ErrorCausesException e11)
        {
            Report("nested", e11);
        }
        try
        {
            After();
        }
        catch (ErrorCausesException e12)
        {
            Report("after", e12);
        }
        try
        {
            Literal();
        }
        catch (ErrorCausesException e13)
        {
            Report("literal", e13);
        }
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            global::ErrorCauses.Second? e2 = null;
            global::ErrorCauses.First? e = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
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
                                First(17);
                            }
                            catch (global::ErrorCauses.First failure)
                            {
                                e = failure;
                                caseIndex = 2;
                                continue;
                            }
                            caseIndex = -1;
                            break;
                        case 1:
                            Report("yielded", e2!);
                            caseIndex = -1;
                            break;
                        case 2:
                            caseIndex = 3;
                            return new ValueResult<int>(1);
                        case 3:
                            try
                            {
                                throw new global::ErrorCauses.Second(e!);
                            }
                            catch (global::ErrorCauses.Second failure)
                            {
                                e2 = failure;
                                caseIndex = 1;
                                continue;
                            }
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        IEnumerable<int> g = Made(fn);
        Core.GeneratorNext(g);
        Core.GeneratorNext(g);
    }
}

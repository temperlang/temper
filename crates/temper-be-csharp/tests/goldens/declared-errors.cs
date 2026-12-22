using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using Step = System.Func<int, int>;

namespace DeclaredErrors;

public static class DeclaredErrorsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly TaskCompletionSource<int> ready;
    internal static readonly TaskCompletionSource<int> later;

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static int Lookup(string key)
    {
        if (key == "a")
        {
            return 1;
        }
        if (key == "b")
        {
            return 2;
        }
        throw new NotFound(key);
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static int Sum(string a, string b)
    {
        int x = Lookup(a);
        int y = Lookup(b);
        return x + y;
    }

    internal static string Shown(string a, string b)
    {
        int total;
        NotFound? caught = null;
        int? held = null;
        try
        {
            held = Sum(a, b);
        }
        catch (NotFound failure)
        {
            caught = failure;
        }
        if (held == null)
        {
            NotFound e = caught!;
            return "no " + e.Key;
        }
        else
        {
            total = held.Value;
        }
        return total.ToString(CultureInfo.InvariantCulture);
    }

    internal static string Made(string key)
    {
        Lookups l;
        NotFound? caught = null;
        Lookups? held = null;
        try
        {
            held = new Lookups(key);
        }
        catch (NotFound failure)
        {
            caught = failure;
        }
        if (held == null)
        {
            NotFound e = caught!;
            return "no " + e.Key;
        }
        else
        {
            l = held;
        }
        return string.Create(CultureInfo.InvariantCulture, $"{l.First} {l.Second}");
    }

    /// <exception cref="BadSign">Where it fails with BadSign.</exception>
    internal static int Sign(string text)
    {
        {
            if (text == "+")
            {
                return 1;
            }
            else if (text == "-")
            {
                return -1;
            }
            else
            {
                throw new BadSign(text);
            }
        }
    }

    /// <exception cref="SignException">Where it fails with SignException.</exception>
    internal static int ParseSign(string text)
    {
        if (text == "")
        {
            throw new EmptyText();
        }
        return Sign(text);
    }

    internal static string Describe(SignException e)
    {
        {
            if (e is EmptyText)
            {
                return "empty";
            }
            else if (e is BadSign)
            {
                return "bad sign " + ((BadSign)e).Text;
            }
            else
            {
                throw Core.Panic("panic");
            }
        }
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static int Rethrown(NotFound p)
    {
        throw Core.Rethrow(p);
    }

    /// <exception cref="ConfigException">Where it fails with ConfigException.</exception>
    internal static int Setting(string name)
    {
        try
        {
            return Lookup(name);
        }
        catch (NotFound e)
        {
            throw new ConfigException(name + ": missing " + e.Key, e);
        }
    }

    /// <returns><c>int Stepper(Step f)</c></returns>
    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static Func<Step, int> Stepper(string key)
    {
        Lookup(key);
        return (Step f) => f(10);
    }

    /// <param name="f"><c>int Step(int x)</c></param>
    internal static int Once(Step f)
    {
        return f(1);
    }

    internal static int Twice(int x)
    {
        return x * 2;
    }

    internal static string Pair(string a, string b)
    {
        try
        {
            int x = Lookup(a);
            int y;
            try
            {
                y = Lookup(b);
            }
            catch (NotFound)
            {
                y = 0;
            }
            return string.Create(CultureInfo.InvariantCulture, $"{x}+{y}");
        }
        catch (NotFound e)
        {
            return "outer " + e.Key;
        }
    }

    /// <exception cref="CoreException">Where it fails with CoreException.</exception>
    internal static int ParsedAt(IReadOnlyDictionary<string, string> m, string key)
    {
        string text = Mapped.Get(m, key);
        return Core.ToInt(text);
    }

    internal static string ParsedOr(IReadOnlyDictionary<string, string> m, string key)
    {
        try
        {
            return ParsedAt(m, key).ToString(CultureInfo.InvariantCulture);
        }
        catch (CoreException e)
        {
            return e is MissingKey ? "missing" : "bad";
        }
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static string Joined(IReadOnlyList<string> keys)
    {
        string add(int i)
        {
            if (i >= keys.Count)
            {
                return "";
            }
            return Lookup(Listed.Get(keys, i)).ToString(CultureInfo.InvariantCulture) + add(i + 1);
        }
        return add(0);
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static string Parity(int n, string key)
    {
        int even(int k)
        {
            if (k == 0)
            {
                return Lookup(key);
            }
            else
            {
                return odd(k - 1);
            }
        }
        int odd(int k2)
        {
            if (k2 == 0)
            {
                return -Lookup(key);
            }
            else
            {
                return even(k2 - 1);
            }
        }
        IReadOnlyList<int> both = Listed.Map(Listed.CreateReadOnlyList<int>(n, n + 1), even);
        return string.Create(CultureInfo.InvariantCulture, $"{Listed.Get(both, 0)},{Listed.Get(both, 1)}");
    }

    internal static string ParityOf(string key)
    {
        try
        {
            return Parity(3, key);
        }
        catch (NotFound e)
        {
            return "no " + e.Key;
        }
    }

    /// <exception cref="global::DeclaredErrors.Detailed">Where it fails with global::DeclaredErrors.Detailed.</exception>
    internal static int Detailed()
    {
        throw new global::DeclaredErrors.Detailed(4, "src", "trace", "help");
    }

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    internal static int Noted(string key)
    {
        console.Log("looking up " + key);
        return Lookup(key);
    }

    internal static string FormatFloat64(double d)
    {
        if (double.IsInfinity(d))
        {
            return d < 0 ? "-Infinity" : "Infinity";
        }
        if (double.IsNaN(d))
        {
            return "NaN";
        }
        string s = d.ToString(global::System.Globalization.CultureInfo.InvariantCulture);
        int e = s.IndexOf('E', global::System.StringComparison.Ordinal);
        string main = e == -1 ? s : s[..e];
        string frac = main.Contains('.', global::System.StringComparison.Ordinal) ? "" : ".0";
        string exp = e == -1 ? "" : string.Concat("e", global::System.MemoryExtensions.AsSpan(s, e + 1));
        return main + frac + exp;
    }

    static DeclaredErrorsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("DeclaredErrors");
        int found;
        try
        {
            found = Lookup("a");
        }
        catch (NotFound)
        {
            found = -1;
        }
        int missing;
        try
        {
            missing = Lookup("z");
        }
        catch (NotFound)
        {
            missing = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{found} {missing}"));
        int n;
        try
        {
            n = Lookup("q");
        }
        catch (NotFound e)
        {
            console.Log("not found: " + e.Key);
            n = 0;
        }
        int m;
        try
        {
            m = Lookup("b");
        }
        catch (NotFound)
        {
            m = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{n} {m}"));
        console.Log(Shown("a", "b") + " " + Shown("a", "x") + " " + Shown("y", "z"));
        int unready;
        int? subject;
        Unready? subject2;
        try
        {
            subject2 = new Unready();
        }
        catch (NotFound e2)
        {
            console.Log("unready: no " + e2.Key);
            subject2 = null;
        }
        subject = subject2 == null ? null : (int?)subject2.Value;
        unready = subject == null ? -1 : subject.Value;
        console.Log(Made("b") + ", " + Made("x") + ", " + unready.ToString(CultureInfo.InvariantCulture));
        {
            IReadOnlyList<string> list = Listed.CreateReadOnlyList<string>("+", "-", "", "x");
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                string t = Listed.Get(list, i);
                i = i + 1;
                int s;
                SignException? caught = null;
                int? held = null;
                try
                {
                    held = ParseSign(t);
                }
                catch (SignException failure)
                {
                    caught = failure;
                }
                if (held == null)
                {
                    SignException e3 = caught!;
                    console.Log(Describe(e3));
                    continue;
                }
                else
                {
                    s = held.Value;
                }
                console.Log(s.ToString(CultureInfo.InvariantCulture));
            }
        }
        int code;
        try
        {
            code = ParseSign("?");
        }
        catch (SignException e4)
        {
            int int32;
            if (e4 is EmptyText)
            {
                int32 = 0;
            }
            else
            {
                int value;
                if (e4 is BadSign)
                {
                    value = 9;
                }
                else
                {
                    throw Core.Panic("panic");
                }
                int32 = value;
            }
            code = int32;
        }
        console.Log(code.ToString(CultureInfo.InvariantCulture));
        NotFound kept = new NotFound("none");
        int v;
        try
        {
            v = Lookup("k");
        }
        catch (NotFound e5)
        {
            kept = e5;
            v = -1;
        }
        IReadOnlyList<NotFound> problems = Listed.CreateReadOnlyList<NotFound>(new NotFound("x"), kept);
        console.Log(v.ToString(CultureInfo.InvariantCulture) + " " + Listed.Join(problems, ",", (NotFound p) => p.Key));
        int w;
        try
        {
            w = Rethrown(kept);
        }
        catch (NotFound e6)
        {
            console.Log("again " + e6.Key);
            w = 0;
        }
        int port;
        try
        {
            port = Setting("port");
        }
        catch (ConfigException e7)
        {
            console.Log(e7.Setting);
            port = -1;
        }
        int first;
        try
        {
            first = Setting("a");
        }
        catch (ConfigException)
        {
            first = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{port} {first}"));
        Func<Step, int> t1;
        try
        {
            t1 = Stepper("z");
        }
        catch (NotFound)
        {
            t1 = Once;
        }
        int called = t1((int x) => x + 1);
        Func<Step, int> t3;
        try
        {
            t3 = Stepper("a");
        }
        catch (NotFound)
        {
            t3 = Once;
        }
        int calledOrElse = t3((int x) => x + 1);
        string t4;
        try
        {
            t4 = Lookup("z").ToString(CultureInfo.InvariantCulture);
        }
        catch (NotFound)
        {
            t4 = "";
        }
        bool empty = t4.Length == 0;
        int t5;
        try
        {
            t5 = Lookup("z");
        }
        catch (NotFound)
        {
            t5 = 4;
        }
        int argued = Twice(t5);
        int t6;
        try
        {
            t6 = Lookup("b");
        }
        catch (NotFound)
        {
            t6 = 0;
        }
        int t7;
        try
        {
            t7 = Lookup("z");
        }
        catch (NotFound)
        {
            t7 = 5;
        }
        int summed = t6 + t7;
        string @string = string.Create(CultureInfo.InvariantCulture, $"{called} {calledOrElse} {(empty ? "true" : "false")} {argued} {summed} <");
        string t8;
        try
        {
            t8 = Lookup("z").ToString(CultureInfo.InvariantCulture);
        }
        catch (NotFound e8)
        {
            t8 = e8.Key;
        }
        console.Log(@string + t8 + ">");
        console.Log(Pair("a", "z") + " " + Pair("z", "a"));
        int total = 0;
        {
            IReadOnlyList<string> list2 = Listed.CreateReadOnlyList<string>("a", "b", "c", "a");
            int length2 = list2.Count;
            int i2 = 0;
            while (i2 < length2)
            {
                string k = Listed.Get(list2, i2);
                i2 = i2 + 1;
                int total2 = total;
                int t2;
                int? held2 = null;
                try
                {
                    held2 = Lookup(k);
                }
                catch (NotFound)
                {
                }
                if (held2 == null)
                {
                    break;
                }
                else
                {
                    t2 = held2.Value;
                }
                total = total2 + t2;
            }
        }
        console.Log(total.ToString(CultureInfo.InvariantCulture));
        IReadOnlyDictionary<string, string> digits = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, string>>(new KeyValuePair<string, string>("a", "12"), new KeyValuePair<string, string>("b", "x")));
        console.Log(ParsedOr(digits, "a") + " " + ParsedOr(digits, "b") + " " + ParsedOr(digits, "c"));
        console.Log(new Retry(503, true).Message);
        Range range = new Range(1, 3.0, "s");
        console.Log(range.Message + ", secret " + (range.HasSecret ? "true" : "false"));
        Wrapped wrapped = new Wrapped(new NotFound("z"), new Retry(1, false), new NotFound("y"), Listed.CreateReadOnlyList<int>(1));
        console.Log(wrapped.Message + ", of " + wrapped.Inner.Key + " " + wrapped.All.Count.ToString(CultureInfo.InvariantCulture));
        Unexpected unexpected = new Unexpected(4, "unexpected `)`");
        DeclaredErrorsException problem = unexpected;
        Exception anyError = unexpected;
        console.Log(unexpected.Message + " at " + unexpected.Offset.ToString(CultureInfo.InvariantCulture) + "; " + problem.Message + "; " + anyError.Message);
        Labeled labeled = new Labeled(7);
        DeclaredErrorsException labeledError = labeled;
        console.Log(labeled.Message + "; " + labeledError.Message + "; " + labeled.ToString() + "; " + labeled.ToString());
        string t9;
        try
        {
            t9 = Joined(Listed.CreateReadOnlyList<string>("a", "b", "a"));
        }
        catch (NotFound)
        {
            t9 = "?";
        }
        string t10;
        try
        {
            t10 = Joined(Listed.CreateReadOnlyList<string>("a", "q"));
        }
        catch (NotFound e9)
        {
            t10 = "no " + e9.Key;
        }
        console.Log(t9 + " " + t10);
        string @string3 = ParityOf("b") + " " + ParityOf("p") + " ";
        int t11;
        try
        {
            t11 = new Keyed("a").Deep(4);
        }
        catch (NotFound)
        {
            t11 = -1;
        }
        string @string2 = @string3 + t11.ToString(CultureInfo.InvariantCulture) + " ";
        int t12;
        try
        {
            t12 = new Keyed("k").Deep(4);
        }
        catch (NotFound)
        {
            t12 = -1;
        }
        console.Log(@string2 + t12.ToString(CultureInfo.InvariantCulture));
        int details;
        try
        {
            details = Detailed();
        }
        catch (global::DeclaredErrors.Detailed e10)
        {
            console.Log(e10.Data_.ToString(CultureInfo.InvariantCulture) + " " + e10.Source_ + " " + e10.StackTrace_ + " " + e10.HelpLink_ + " " + e10.GetCause());
            details = 0;
        }
        try
        {
            Noted("z");
        }
        catch (NotFound)
        {
        }
        try
        {
            Noted("a");
        }
        catch (NotFound e11)
        {
            console.Log("missing " + e11.Key);
        }
        try
        {
            Noted("y");
        }
        catch (NotFound e12)
        {
            console.Log("missing " + e12.Key);
        }
        ready = new TaskCompletionSource<int>();
        later = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn4()
        {
            int caseIndex = 0;
            int before = 0;
            int r = 0;
            int m = 0;
            int c = 0;
            int around = 0;
            int a = 0;
            int waited = 0;
            Task<int>? awaited = null;
            Exception? e3 = null;
            Task<int>? awaited2 = null;
            NotFound? e4 = null;
            Task<int>? awaited3 = null;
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
                                before = Lookup("x");
                            }
                            catch (NotFound)
                            {
                                before = -2;
                            }
                            try
                            {
                                Noted("w");
                            }
                            catch (NotFound)
                            {
                            }
                            caseIndex = 3;
                            break;
                        case 1:
                            r = -3;
                            caseIndex = 2;
                            break;
                        case 2:
                            try
                            {
                                m = Lookup("v");
                            }
                            catch (NotFound)
                            {
                                m = -2;
                            }
                            try
                            {
                                c = Lookup("u");
                            }
                            catch (NotFound e)
                            {
                                console.Log("async missing " + e.Key);
                                c = -1;
                            }
                            try
                            {
                                Noted("t");
                            }
                            catch (NotFound)
                            {
                            }
                            try
                            {
                                Noted("s");
                            }
                            catch (NotFound e2)
                            {
                                console.Log("async missing " + e2.Key);
                            }
                            console.Log(string.Create(CultureInfo.InvariantCulture, $"async {before} {r} {m} {c}"));
                            caseIndex = 7;
                            break;
                        case 3:
                            awaited = ready.Task;
                            caseIndex = 4;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            try
                            {
                                r = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                            break;
                        case 5:
                            {
                                if (e3! is NotFound)
                                {
                                    console.Log("around missing " + ((NotFound)e3!).Key);
                                }
                                else
                                {
                                    console.Log("around other");
                                }
                            }
                            around = -1;
                            caseIndex = 6;
                            break;
                        case 6:
                            try
                            {
                                waited = Lookup("q");
                            }
                            catch (NotFound failure)
                            {
                                e4 = failure;
                                caseIndex = 9;
                                continue;
                            }
                            caseIndex = 10;
                            break;
                        case 7:
                            awaited2 = ready.Task;
                            caseIndex = 8;
                            global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 8:
                            try
                            {
                                a = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                                around = Lookup("r" + a.ToString(CultureInfo.InvariantCulture));
                            }
                            catch (Exception failure) when (failure is CoreException || failure is DeclaredErrorsException)
                            {
                                e3 = failure;
                                caseIndex = 5;
                                continue;
                            }
                            caseIndex = 6;
                            break;
                        case 9:
                            console.Log("waiting, missing " + e4!.Key);
                            caseIndex = 12;
                            break;
                        case 10:
                            console.Log(string.Create(CultureInfo.InvariantCulture, $"async {around} {waited}"));
                            return Core.Done<Tuple<object?>>();
                        case 11:
                            waited = -9;
                            caseIndex = 10;
                            break;
                        case 12:
                            awaited3 = later.Task;
                            caseIndex = 13;
                            global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 13:
                            try
                            {
                                waited = global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 11;
                                continue;
                            }
                            caseIndex = 10;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn4);
        global::TemperLang.Core.Async.CompletePromise(ready, 5);
        global::TemperLang.Core.Async.CompletePromise(later, 7);
    }
}

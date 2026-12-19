using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using TemperLang.Std.Regex;
using PlainStep = System.Func<int, int>;
using Step = System.Func<int, int>;

namespace ErrorParams;

public static class ErrorParamsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly IReadOnlyList<string> ks;
    internal static readonly IReadOnlyDictionary<string, int> m;

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static int Find(string key)
    {
        if (key == "one")
        {
            return 1;
        }
        if (key == "two")
        {
            return 2;
        }
        throw new Missing(key);
    }

    /// <param name="f"><c>R Mapper&lt;T, R&gt;(T item)</c></param>
    internal static IReadOnlyList<R> MapAll<T, R>(IReadOnlyList<T> xs, Func<T, R> f)
    {
        IList<R> @out = new List<R>();
        {
            int length = xs.Count;
            int i = 0;
            while (i < length)
            {
                T x = global::TemperLang.Core.Listed.Get(xs, i);
                i = i + 1;
                @out.Add(f(x));
            }
        }
        return global::TemperLang.Core.Listed.ToReadOnlyList(@out);
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static IReadOnlyList<int> Found(IReadOnlyList<string> keys)
    {
        return MapAll(keys, (string k) => Find(k));
    }

    internal static string Shown(IReadOnlyList<string> keys)
    {
        IReadOnlyList<int> ns;
        Missing? caught = null;
        IReadOnlyList<int>? held = null;
        try
        {
            held = Found(keys);
        }
        catch (Missing failure)
        {
            caught = failure;
        }
        if (held == null)
        {
            Missing e = caught!;
            return "missing " + e.Key;
        }
        else
        {
            ns = held;
        }
        return global::TemperLang.Core.Listed.Join(ns, ",", (int n) => n.ToString(CultureInfo.InvariantCulture));
    }

    /// <param name="f"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static int Applied(Func<int, int> f, int n)
    {
        return f(n);
    }

    /// <param name="a"><c>int Mapper&lt;string, int&gt;(string item)</c></param>
    /// <param name="b"><c>int Mapper&lt;string, int&gt;(string item)</c></param>
    internal static int Both(Func<string, int> a, Func<string, int> b, string key)
    {
        return a(key) + b(key);
    }

    /// <exception cref="Unknown">Where it fails with Unknown.</exception>
    internal static int Word(string key)
    {
        if (key == "ten")
        {
            return 10;
        }
        throw new Unknown(key);
    }

    internal static string Either(string key)
    {
        int n;
        ErrorParamsException? caught = null;
        int? held = null;
        try
        {
            held = Both((string item) => Find(item), (string item2) => Word(item2), key);
        }
        catch (ErrorParamsException failure)
        {
            caught = failure;
        }
        if (held == null)
        {
            ErrorParamsException e = caught!;
            string @string;
            if (e is Missing)
            {
                @string = "no " + ((Missing)e).Key;
            }
            else
            {
                string value;
                if (e is Unknown)
                {
                    value = "unknown " + ((Unknown)e).Word;
                }
                else
                {
                    throw Core.Panic("panic");
                }
                @string = value;
            }
            return @string;
        }
        else
        {
            n = held.Value;
        }
        return n.ToString(CultureInfo.InvariantCulture);
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static string Parts(IReadOnlyList<string> keys)
    {
        IReadOnlyList<string> found = global::TemperLang.Core.Listed.Filter(keys, (string k) => Find(k) > 1);
        int total = global::TemperLang.Core.Listed.ReduceFrom(keys, 0, (int n, string k2) => n + Find(k2));
        return global::TemperLang.Core.Listed.Join(found, ",", (string k3) => k3) + " " + total.ToString(CultureInfo.InvariantCulture) + " " + global::TemperLang.Core.Listed.Join(keys, "+", (string k4) => Find(k4).ToString(CultureInfo.InvariantCulture));
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static string Reduced()
    {
        string fn(string a, string b)
        {
            if (Find(b) > 0)
            {
                return a + b;
            }
            else
            {
                return a;
            }
        }
        return global::TemperLang.Core.Listed.Reduce(ks, (Func<string, string, string>)fn);
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static IReadOnlyList<string> SortedByKey()
    {
        return global::TemperLang.Core.Listed.Sorted(ks, (string a, string b) => Find(a) - Find(b));
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static void SortedHere()
    {
        IList<string> b = new List<string>();
        global::TemperLang.Core.Listed.AddAll(b, ks);
        global::TemperLang.Core.Listed.Sort(b, (string x, string y) => Find(y) - Find(x));
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static void Each()
    {
        {
            int length = ks.Count;
            int i = 0;
            while (i < length)
            {
                string k = global::TemperLang.Core.Listed.Get(ks, i);
                i = i + 1;
                console.Log("each " + Find(k).ToString(CultureInfo.InvariantCulture));
            }
        }
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static void Codes()
    {
        {
            string @string = "ox";
            int i = 0;
            while (StringUtil.HasIndex(@string, i))
            {
                int c = StringUtil.Get(@string, i);
                i = StringUtil.Next(@string, i);
                console.Log("code " + Find(c == 111 ? "one" : "six").ToString(CultureInfo.InvariantCulture));
            }
        }
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static void Entries()
    {
        Mapped.ForEach(m, (string k, int v) => console.Log("entry " + k + " " + v.ToString(CultureInfo.InvariantCulture)));
        Mapped.ForEach(m, (string k2, int v2) => console.Log(string.Create(CultureInfo.InvariantCulture, $"entry {Find(k2)} {v2}")));
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static IReadOnlyList<int> Listed()
    {
        return Mapped.ToListWith(m, (string k, int v) => Find(k) + v);
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static IList<int> Built()
    {
        return new List<int>(Mapped.ToListWith(m, (string k, int v) => Find(k) + v));
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static Holder Holding(string key)
    {
        return new Holder(Find, key);
    }

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    internal static IReadOnlyList<T> MapTwice<T>(IReadOnlyList<T> xs, Func<T, T> f)
    {
        IReadOnlyList<T> once = MapAll(xs, f);
        return global::TemperLang.Core.Listed.Map(once, f);
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static int UpToTwo(int n)
    {
        if (n > 2)
        {
            throw new Missing(n.ToString(CultureInfo.InvariantCulture));
        }
        return n + 1;
    }

    internal static int RunSteps(IReadOnlyList<Step> steps, int x)
    {
        int t = 0;
        {
            int length = steps.Count;
            int i = 0;
            while (i < length)
            {
                Step s = global::TemperLang.Core.Listed.Get(steps, i);
                i = i + 1;
                t = t + s(x);
            }
        }
        return t;
    }

    /// <param name="f"><c>int Step(int x)</c></param>
    internal static void AddStep(IList<Step> steps, Step f)
    {
        steps.Add(f);
    }

    /// <param name="f"><c>int PlainStep(int x)</c></param>
    internal static int ApplyPlain(PlainStep f, int x)
    {
        return f(x);
    }

    internal static int PlusOne(int n)
    {
        return n + 1;
    }

    /// <exception cref="Missing">Where it fails with Missing.</exception>
    internal static string Keyed(string text)
    {
        string fn(Match m)
        {
            console.Log("seen " + m.Full.Value);
            return Find(m.Full.Value).ToString(CultureInfo.InvariantCulture);
        }
        return new Regex(new Repeat(new CodeSet(global::TemperLang.Core.Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122)), false), 1, null, false)).Replace(text, fn);
    }

    internal static string Bracketed(Match m)
    {
        return "<" + m.Full.Value + ">";
    }

    static ErrorParamsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorParams");
        IReadOnlyList<int> doubled = MapAll(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(1, 2, 3), (int n) => n * 2);
        Func<int, int> safe = (int n) => n + 1;
        console.Log(global::TemperLang.Core.Listed.Join(doubled, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + " " + safe(1).ToString(CultureInfo.InvariantCulture));
        IReadOnlyList<int> named;
        try
        {
            named = MapAll(global::TemperLang.Core.Listed.CreateReadOnlyList<string>("two", "one"), (Func<string, int>)Find);
        }
        catch (Missing)
        {
            named = global::TemperLang.Core.Listed.CreateReadOnlyList<int>();
        }
        console.Log(Shown(global::TemperLang.Core.Listed.CreateReadOnlyList<string>("one", "two")) + " " + Shown(global::TemperLang.Core.Listed.CreateReadOnlyList<string>("one", "six", "ten")) + " " + named.Count.ToString(CultureInfo.InvariantCulture));
        int six;
        try
        {
            six = Applied((int n) => n * 3, 2);
        }
        catch (Missing)
        {
            six = -1;
        }
        console.Log(six.ToString(CultureInfo.InvariantCulture));
        int twelve;
        try
        {
            twelve = Both((Func<string, int>)Find, (string k) => 10, "two");
        }
        catch (Missing)
        {
            twelve = -1;
        }
        int lost;
        try
        {
            lost = Both((Func<string, int>)Find, (Func<string, int>)Find, "six");
        }
        catch (Missing e)
        {
            console.Log("lost " + e.Key);
            lost = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{twelve} {lost}"));
        console.Log(Either("one") + " " + Either("ten"));
        string t1;
        try
        {
            t1 = Parts(global::TemperLang.Core.Listed.CreateReadOnlyList<string>("one", "two"));
        }
        catch (Missing)
        {
            t1 = "?";
        }
        console.Log(t1);
        string t2;
        try
        {
            t2 = Parts(global::TemperLang.Core.Listed.CreateReadOnlyList<string>("one", "six"));
        }
        catch (Missing e2)
        {
            t2 = "missing " + e2.Key;
        }
        console.Log(t2);
        console.Log(global::TemperLang.Core.Listed.Join(global::TemperLang.Core.Listed.Sorted(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(3, 1, 2), (int a, int b) => a - b), ",", (int n) => n.ToString(CultureInfo.InvariantCulture)));
        ks = global::TemperLang.Core.Listed.CreateReadOnlyList<string>("one", "two", "six");
        m = Mapped.ConstructMap(global::TemperLang.Core.Listed.CreateReadOnlyList<KeyValuePair<string, int>>(new KeyValuePair<string, int>("one", 1), new KeyValuePair<string, int>("six", 2)));
        IList<int> safeBuilt = new List<int>(Mapped.ToListWith(m, (string k, int v) => v * 10));
        safeBuilt.Add(30);
        string t3;
        try
        {
            t3 = Reduced();
        }
        catch (Missing)
        {
            t3 = "r";
        }
        int t4;
        try
        {
            t4 = SortedByKey().Count;
        }
        catch (Missing)
        {
            t4 = -1;
        }
        console.Log(t3 + " " + t4.ToString(CultureInfo.InvariantCulture));
        try
        {
            SortedHere();
        }
        catch (Missing)
        {
            console.Log("sort failed");
        }
        try
        {
            Each();
        }
        catch (Missing)
        {
            console.Log("each failed");
        }
        try
        {
            Codes();
        }
        catch (Missing)
        {
            console.Log("codes failed");
        }
        try
        {
            Entries();
        }
        catch (Missing)
        {
            console.Log("entries failed");
        }
        int t5;
        try
        {
            t5 = Listed().Count;
        }
        catch (Missing)
        {
            t5 = -2;
        }
        string @string1 = t5.ToString(CultureInfo.InvariantCulture) + " ";
        int t6;
        try
        {
            t6 = Built().Count;
        }
        catch (Missing)
        {
            t6 = -3;
        }
        console.Log(@string1 + t6.ToString(CultureInfo.InvariantCulture) + " " + global::TemperLang.Core.Listed.Join(global::TemperLang.Core.Listed.AsReadOnly(safeBuilt), ",", (int n) => n.ToString(CultureInfo.InvariantCulture)));
        Holder held = new Holder((string k) => 4, "four");
        Holder? heldTwo;
        try
        {
            heldTwo = Holding("two");
        }
        catch (Missing)
        {
            heldTwo = null;
        }
        Holder? heldSix;
        try
        {
            heldSix = Holding("six");
        }
        catch (Missing e3)
        {
            console.Log("missing " + e3.Key);
            heldSix = null;
        }
        string @string2 = held.N.ToString(CultureInfo.InvariantCulture) + " ";
        int? subject = heldTwo == null ? null : (int?)heldTwo.N;
        string value1 = @string2 + (subject == null ? -1 : subject.Value).ToString(CultureInfo.InvariantCulture) + " ";
        int? subject2 = heldSix == null ? null : (int?)heldSix.N;
        console.Log(value1 + (subject2 == null ? -1 : subject2.Value).ToString(CultureInfo.InvariantCulture));
        IReadOnlyList<int> bumped = global::TemperLang.Core.Listed.Map(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(1, 2), safe);
        IReadOnlyList<int> twice = MapTwice(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(1, 2), safe);
        IReadOnlyList<int> failed;
        try
        {
            failed = MapTwice(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(1, 2), (Func<int, int>)UpToTwo);
        }
        catch (Missing e4)
        {
            console.Log("missing " + e4.Key);
            failed = global::TemperLang.Core.Listed.CreateReadOnlyList<int>();
        }
        console.Log(global::TemperLang.Core.Listed.Join(bumped, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + " " + global::TemperLang.Core.Listed.Join(twice, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + " " + failed.Count.ToString(CultureInfo.InvariantCulture));
        IReadOnlyList<Step> stepList = global::TemperLang.Core.Listed.CreateReadOnlyList<Step>(PlusOne, (int n) => n * 2);
        IList<Step> stepBuilder = new List<Step>();
        stepBuilder.Add(PlusOne);
        AddStep(stepBuilder, (int n) => n * 10);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"steps {RunSteps(stepList, 3)} {(RunSteps(global::TemperLang.Core.Listed.ToReadOnlyList(stepBuilder), 1))} {stepBuilder.Count}"));
        IList<Step> failingSteps = new List<Step>();
        AddStep(failingSteps, (int n) => Find("three") + n);
        int stepsFailed;
        try
        {
            stepsFailed = RunSteps(global::TemperLang.Core.Listed.ToReadOnlyList(failingSteps), 0);
        }
        catch (Missing e5)
        {
            console.Log("missing " + e5.Key);
            stepsFailed = -1;
        }
        PlainStep firstPlain = global::TemperLang.Core.Listed.Get(stepBuilder, 0);
        Step backToStep = firstPlain;
        Func<int, int> asMapper = firstPlain;
        IReadOnlyList<int> mappedOnce = global::TemperLang.Core.Listed.Map(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(1, 2), firstPlain);
        IReadOnlyList<int> mappedKept = global::TemperLang.Core.Listed.Map(global::TemperLang.Core.Listed.CreateReadOnlyList<int>(3), asMapper);
        PlainStep mapperPlain = asMapper;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"converted {firstPlain(1)} {ApplyPlain(firstPlain, 2)} {backToStep(3)} {(RunSteps(global::TemperLang.Core.Listed.CreateReadOnlyList<Step>(backToStep, firstPlain), 0))} {stepsFailed}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"mapped {(global::TemperLang.Core.Listed.Join(mappedOnce, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)))} {(global::TemperLang.Core.Listed.Get(mappedKept, 0))} {ApplyPlain(mapperPlain, 5)}"));
        string allKeyed;
        try
        {
            allKeyed = Keyed("one+two");
        }
        catch (Missing)
        {
            allKeyed = "?";
        }
        string noneKeyed;
        try
        {
            noneKeyed = Keyed("one+six+ten");
        }
        catch (Missing e6)
        {
            noneKeyed = "missing " + e6.Key;
        }
        string plain = new Regex(new CodePoints("o")).Replace("two", (Match m) => "0");
        console.Log(allKeyed + " " + noneKeyed + " " + plain + " " + new Regex(new CodePoints("w")).Replace("two", Bracketed));
    }
}

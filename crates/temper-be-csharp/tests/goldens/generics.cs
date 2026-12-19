using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Generics;

public static class GenericsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly IDictionary<string, int> tally;

    internal static T Tagged<S, T>(T x)
        where S : class, IScene
    {
        return x;
    }

    internal static int CountOf<T>(int n)
    {
        IList<T> b = new List<T>();
        return b.Count + n;
    }

    internal static T Relayed<S, T>(T x)
        where S : class, IScene
    {
        return Tagged<S, T>(x);
    }

    internal static KeyValuePair<A, IReadOnlyList<B>> HalfPair<A, B>(A a)
    {
        return new KeyValuePair<A, IReadOnlyList<B>>(a, Listed.CreateReadOnlyList<B>());
    }

    internal static Optional<T> Opt<T>(Optional<T> x)
    {
        return x;
    }

    /// <param name="f"><c>int Mapper&lt;T, int&gt;(T item)</c></param>
    internal static int Scaled<T>(T x, Func<T, int> f, int? scale = null)
    {
        int scale2 = scale ?? 1;
        return f(x) * scale2;
    }

    /// <param name="f"><c>string EntryMapper&lt;A, B, string&gt;(A key, B value)</c></param>
    internal static string Joined<A, B>(A a, B b, Func<A, B, string> f)
    {
        return f(a, b);
    }

    internal static bool NoneIn(int length)
    {
        return length == 0;
    }

    public static T First<T>(IReadOnlyList<T> items, T fallback)
    {
        if (NoneIn(items.Count))
        {
            return fallback;
        }
        else
        {
            return Listed.Get(items, 0);
        }
    }

    internal static T Held<T>(IHolder<T> h)
    {
        return h.Held;
    }

    internal static int Total(IReadOnlyList<int> ns)
    {
        int sum = 0;
        {
            int i = 0;
            while (i < ns.Count)
            {
                sum = sum + Listed.Get(ns, i);
                i = i + 1;
            }
        }
        return sum;
    }

    internal static int Scenes(IReadOnlyList<IScene> xs)
    {
        return xs.Count;
    }

    internal static void Indexed()
    {
        IList<int> counts = new List<int>();
        counts.Add(1);
        counts.Add(10);
        int at = 0;
        {
            int k = at;
            Listed.Set(counts, k, Listed.Get(counts, k) + 4);
        }
        {
            Listed.Set(counts, 1, Listed.Get(counts, 1) * 3);
        }
        int was;
        int k2;
        int t = at;
        at = t + 1;
        k2 = t;
        int t2 = Listed.Get(counts, k2);
        Listed.Set(counts, k2, t2 + 1);
        was = t2;
        int pre;
        int k3 = at;
        int t3 = Listed.Get(counts, k3) + 1;
        Listed.Set(counts, k3, t3);
        pre = t3;
        int post;
        int t4 = Listed.Get(counts, 0);
        Listed.Set(counts, 0, t4 - 1);
        post = t4;
        int down;
        int t5 = Listed.Get(counts, 0) - 1;
        Listed.Set(counts, 0, t5);
        down = t5;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{was} {pre} {post} {down} {at}"));
    }

    internal static void Both()
    {
        int x = 1;
        int y = 10;
        int t1 = x;
        x = t1 + 1;
        int t21 = y;
        y = t21 + 1;
        int locals = t1 + t21;
        Counter p = new Counter(100);
        Counter q = new Counter(1000);
        int t31 = p.N;
        p.N = t31 + 1;
        int t41 = q.N;
        q.N = t41 + 1;
        int fields = t31 + t41;
        int t51 = p.N;
        p.N = t51 + 1;
        int t6 = p.N;
        p.N = t6 + 1;
        int same = t51 + t6;
        IList<int> a = new List<int>();
        a.Add(3);
        IList<int> b = new List<int>();
        b.Add(30);
        int i = 0;
        int k1 = i;
        int t7 = Listed.Get(a, k1);
        Listed.Set(a, k1, t7 + 1);
        int k21 = i;
        int t8 = Listed.Get(b, k21);
        Listed.Set(b, k21, t8 + 1);
        int items = t7 + t8;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{locals} {x} {y} {fields} {same} {p.N} {q.N} {items} {Listed.Get(a, 0)} {Listed.Get(b, 0)}"));
    }

    /// <exception cref="MissingKey">Where it fails with MissingKey.</exception>
    internal static int Bump(string key)
    {
        {
            {
                tally[key] = Mapped.Get(tally, key) - 1;
            }
        }
        int before;
        int t = Mapped.Get(tally, key);
        tally[key] = t + 1;
        before = t;
        int after;
        int t2 = Mapped.Get(tally, key) + 1;
        tally[key] = t2;
        after = t2;
        return before + after;
    }

    internal static bool FirstSame(IReadOnlyList<int> a, IReadOnlyList<int> b)
    {
        return Listed.Get(a, 0) == Listed.Get(b, 0);
    }

    static GenericsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Generics");
        IReadOnlyList<int> ns = Listed.CreateReadOnlyList<int>(1, 2, 3);
        IReadOnlyList<int> none = Listed.CreateReadOnlyList<int>();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Total(ns)} {First(ns, 0)} {First(none, -1)}"));
        console.Log(First(Listed.CreateReadOnlyList<string>("a", "b"), "z"));
        Box<string> box = new Box<string>("boxed");
        console.Log(Held(box));
        KeyValuePair<string, int> pair = box.PairWith(7);
        console.Log(pair.Key + " " + pair.Value.ToString(CultureInfo.InvariantCulture));
        Shelf<Named> shelf = new Shelf<Named>(Listed.CreateReadOnlyList<Named>(new Named("ann"), new Named("bo")));
        string? subject = shelf.FirstName();
        console.Log(subject == null ? "none" : subject);
        IReadOnlyList<Named> noNames = Listed.CreateReadOnlyList<Named>();
        Shelf<Named> empty = new Shelf<Named>(noNames);
        string? subject2 = empty.FirstName();
        console.Log(subject2 == null ? "none" : subject2);
        int n = shelf.Tally<Named>(1) + shelf.Tally<Named>(2);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Tagged<IScene, int>(4)} {Tagged<IScene, string>("t")} {CountOf<object>(3)} {Relayed<Stage, int>(5)} {n}"));
        KeyValuePair<int, IReadOnlyList<object>> half = HalfPair<int, object>(8);
        KeyValuePair<string, IReadOnlyList<object>> halfToo = HalfPair<string, object>("h");
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{half.Key} {half.Value.Count} {halfToo.Key}"));
        object? optNone = Optional.OrNull<object>(Opt<object>(Optional<object>.None));
        int? optSome = Optional.ToNullable<int>(Opt(Optional.Of<int>(6)));
        string @string = (optNone == null ? "true" : "false") + " " + (optSome == null ? 0 : optSome.Value).ToString(CultureInfo.InvariantCulture) + " ";
        string? subject3 = Optional.OrNull<string>(Opt<string>(Optional<string>.None));
        console.Log(@string + (subject3 == null ? "-" : subject3));
        int one = Scaled(2, (int y) => y + 1);
        int two = Scaled(2, (int y) => y * 2, 10);
        string three = Joined(3, "s", (int a, string b) => a.ToString(CultureInfo.InvariantCulture) + b);
        string four = box.Applied((string s) => s + "!");
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{one} {two} {three} {four}"));
        IReadOnlyList<string> shown = Listed.Map(ns, (int x) => "<" + x.ToString(CultureInfo.InvariantCulture) + ">");
        string firstShown = Listed.Get(shown, 0);
        string five = box.Applied((string s) => s + "?");
        console.Log(firstShown + " " + Listed.Join(shown, ",", (string s) => s) + " " + five + " " + Scenes(Listed.CreateReadOnlyList<IScene>(new Stage())).ToString(CultureInfo.InvariantCulture));
        IList<string> builder = new List<string>();
        builder.Add("x");
        builder.Add("y");
        Listed.Add(builder, "w", 0);
        console.Log(builder.Count.ToString(CultureInfo.InvariantCulture) + " " + Listed.Get(builder, 0) + " " + Listed.RemoveLast(builder));
        IReadOnlyList<string> built = Listed.ToReadOnlyList(builder);
        console.Log(built.Count.ToString(CultureInfo.InvariantCulture) + " " + Listed.GetOr(built, 5, "?") + " " + Listed.Get(Listed.Slice(built, 1, 2), 0));
        IReadOnlyDictionary<string, int> m = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, int>>(new KeyValuePair<string, int>("a", 1), new KeyValuePair<string, int>("b", 2)));
        int t9;
        try
        {
            t9 = Mapped.Get(m, "b");
        }
        catch (MissingKey)
        {
            t9 = -1;
        }
        string value1 = t9.ToString(CultureInfo.InvariantCulture) + " ";
        int t10;
        try
        {
            t10 = Mapped.Get(m, "c");
        }
        catch (MissingKey)
        {
            t10 = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{value1}{t10} {(m.ContainsKey("a") ? "true" : "false")} {m.Count}"));
        IDictionary<string, int?> mb = new TemperLang.Core.OrderedDictionary<string, int?>();
        mb["q"] = 5;
        mb["n"] = null;
        int? subject4 = Mapped.GetOrDefault(mb, "q", 0);
        string @string2 = (subject4 == null ? -2 : subject4.Value).ToString(CultureInfo.InvariantCulture) + " ";
        int? subject5 = Mapped.GetOrDefault(mb, "n", 0);
        console.Log(@string2 + (subject5 == null ? -2 : subject5.Value).ToString(CultureInfo.InvariantCulture) + " " + (mb.ContainsKey("n") ? "true" : "false"));
        string? subject6;
        int? subject7 = Core.RemoveGet(mb, "q");
        subject6 = subject7 == null ? null : subject7.Value.ToString(CultureInfo.InvariantCulture);
        console.Log(subject6 == null ? "null" : subject6);
        int? subject8 = Mapped.GetOrDefault(mb, "z", null);
        string @string3 = (subject8 == null ? -3 : subject8.Value).ToString(CultureInfo.InvariantCulture) + " ";
        string? subject9 = Listed.GetOrNull(built, 7);
        console.Log(@string3 + (subject9 == null ? "none" : subject9));
        console.Log(Mapped.Keys(mb).Count.ToString(CultureInfo.InvariantCulture));
        Indexed();
        Both();
        tally = new TemperLang.Core.OrderedDictionary<string, int>();
        tally["k"] = 2;
        int t11;
        try
        {
            t11 = Bump("k");
        }
        catch (MissingKey)
        {
            t11 = -1;
        }
        string @string5 = t11.ToString(CultureInfo.InvariantCulture) + " ";
        int t12;
        try
        {
            t12 = Bump("z");
        }
        catch (MissingKey)
        {
            t12 = -1;
        }
        string @string4 = @string5 + t12.ToString(CultureInfo.InvariantCulture) + " ";
        int t13;
        try
        {
            t13 = Mapped.Get(tally, "k");
        }
        catch (MissingKey)
        {
            t13 = -1;
        }
        console.Log(@string4 + t13.ToString(CultureInfo.InvariantCulture));
        console.Log((FirstSame(Listed.CreateReadOnlyList<int>(1000), Listed.CreateReadOnlyList<int>(1000)) ? "true" : "false") + " " + (FirstSame(Listed.CreateReadOnlyList<int>(1000), Listed.CreateReadOnlyList<int>(7)) ? "true" : "false"));
    }
}

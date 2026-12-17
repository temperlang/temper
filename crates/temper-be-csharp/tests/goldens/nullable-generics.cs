using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace NullableGenerics;

public static class NullableGenericsGlobal
{
    public static Optional<T> FirstOrNull<T>(IReadOnlyList<T> ls)
    {
        if (ls.Count == 0)
        {
            return Optional<T>.None;
        }
        else
        {
            return Listed.Get(ls, 0);
        }
    }

    public static T WithDefault<T>(T x, Optional<T> y = default)
    {
        T y2 = y.HasValue ? y.Value : x;
        return y2;
    }

    internal static KeyValuePair<A, Optional<B>> HalfNamed<A, B>(A a)
        where B : Named
    {
        return new KeyValuePair<A, Optional<B>>(a, Optional<B>.None);
    }

    internal static T Known<T>(Optional<T> x)
    {
        return x.Value;
    }

    internal static int? Positive(int n)
    {
        if (n > 0)
        {
            return n;
        }
        else
        {
            return null;
        }
    }

    public static T Pick<T>(T x, IReadOnlyList<Optional<T>> ls)
    {
        {
            Optional<T> subject = Listed.Get(ls, 0);
            if (!subject.HasValue)
            {
                return x;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <param name="f"><c>Optional&lt;T&gt; Mapper&lt;T, Optional&lt;T&gt;&gt;(T item)</c></param>
    public static T TryMap<T>(T x, Func<T, Optional<T>> f)
    {
        {
            Optional<T> subject = f(x);
            if (!subject.HasValue)
            {
                return x;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    public static KeyValuePair<TA, Optional<TB>> PairUp<TA, TB>(TA a, TB b)
    {
        return new KeyValuePair<TA, Optional<TB>>(a, b);
    }

    public static IReadOnlyList<T> Compact<T>(IReadOnlyList<Optional<T>> ls)
    {
        IList<T> b = new List<T>();
        {
            int length = ls.Count;
            int i = 0;
            while (i < length)
            {
                Optional<T> x = Listed.Get(ls, i);
                i = i + 1;
                if (x.HasValue)
                {
                    b.Add(x.Value);
                }
            }
        }
        return Listed.ToReadOnlyList(b);
    }

    public static void Fill(IList<Optional<int>> b)
    {
        b.Add(Optional<int>.None);
        b.Add(Optional.Of<int>(7));
    }

    public static int Total(IReadOnlyDictionary<string, Optional<int>> m)
    {
        int n = 0;
        void fn(string k, int? v)
        {
            if (v != null)
            {
                n = n + v.Value;
            }
        }
        Mapped.ForEach(m, (string a1, Optional<int> a2) => fn(a1, Optional.ToNullable<int>(a2)));
        return n;
    }

    internal static int Size<W>(Box<W> b)
    {
        return b.All().Count;
    }

    internal static W Relay<W>(W w)
    {
        return Pick(w, Listed.CreateReadOnlyList<Optional<W>>(Optional<W>.None));
    }

    internal static int? Halve(int i)
    {
        if (Core.ModSafe(i, 2) == 0)
        {
            return Core.DivSafe(i, 2);
        }
        else
        {
            return null;
        }
    }

    internal static string? DropS(string s)
    {
        if (s == "s")
        {
            return null;
        }
        else
        {
            return s;
        }
    }

    internal static int Take(IHolder<Optional<int>> h)
    {
        {
            int? subject = Optional.ToNullable<int>(h.Get());
            if (subject == null)
            {
                return 0;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    internal static IHolder<Optional<int>> Mk()
    {
        return new Held<int>(3);
    }

    internal static IHolder<Optional<W>> Up<W>(Held<W> b)
    {
        return b;
    }

    internal static string Shown(IHolder<Optional<int>> h)
    {
        int? subject1 = Optional.ToNullable<int>(h.Get());
        return (subject1 == null ? -1 : subject1.Value).ToString(CultureInfo.InvariantCulture);
    }

    static NullableGenericsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("NullableGenerics");
        IReadOnlyList<string> strings = Listed.CreateReadOnlyList<string>("a", "b");
        IReadOnlyList<string> noStrings = Listed.CreateReadOnlyList<string>();
        IReadOnlyList<int> ints = Listed.CreateReadOnlyList<int>(1, 2);
        string? a = Optional.OrNull<string>(FirstOrNull(strings));
        string? b = Optional.OrNull<string>(FirstOrNull(noStrings));
        int? c = Optional.ToNullable<int>(FirstOrNull(ints));
        console.Log((a == null ? "true" : "false") + " " + (b == null ? "true" : "false") + " " + (c == null ? "true" : "false"));
        string? subject26 = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>("x")));
        console.Log(subject26 == null ? "none" : subject26);
        int? subject2 = Optional.ToNullable<int>(FirstOrNull(Listed.Slice(ints, 1, 2)));
        int? subject3 = Optional.ToNullable<int>(FirstOrNull(Listed.CreateReadOnlyList<int>(3)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{(subject2 == null ? -1 : subject2.Value)} {(subject3 == null ? -1 : subject3.Value)}"));
        Slot<string> slot = new Slot<string>("s");
        console.Log((Optional.OrNull<string>(slot.Kept(true)) == null ? "true" : "false") + " " + (Optional.OrNull<string>(slot.Kept(false)) == null ? "true" : "false"));
        string? subject4 = Optional.OrNull<string>(new Slot<string>("s").Kept(true));
        console.Log(subject4 == null ? "none" : subject4);
        IReadOnlyList<Named> nameds = Listed.CreateReadOnlyList<Named>(new Named("m"));
        IReadOnlyList<Named> noNameds = Listed.CreateReadOnlyList<Named>();
        Named? n = Optional.OrNull<Named>(FirstOrNull(Listed.CreateReadOnlyList<Named>(new Named("n"))));
        string @string = (Optional.OrNull<Named>(FirstOrNull(nameds)) == null ? "true" : "false") + " " + (Optional.OrNull<Named>(FirstOrNull(noNameds)) == null ? "true" : "false") + " ";
        string? subject5 = n == null ? null : n.Name;
        console.Log(@string + (subject5 == null ? "none" : subject5));
        string? subject6;
        Named? subject7 = Optional.OrNull<Named>(FirstOrNull(noNameds));
        subject6 = subject7 == null ? null : subject7.Name;
        console.Log(subject6 == null ? "none" : subject6);
        console.Log(WithDefault("a", Optional.Of<string>("b")));
        console.Log(WithDefault("a"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{WithDefault(1)} {WithDefault("c")} {WithDefault(4, Optional.Of<int>(5))}"));
        KeyValuePair<int, Optional<Named>> halfThree = HalfNamed<int, Named>(3);
        KeyValuePair<int, Optional<Named>> halfMade = HalfNamed<int, Named>(9);
        console.Log(halfThree.Key.ToString(CultureInfo.InvariantCulture) + " " + (Optional.OrNull<Named>(halfThree.Value) == null ? "true" : "false") + " " + (Optional.OrNull<Named>(halfMade.Value) == null ? "true" : "false"));
        Named got;
        try
        {
            got = Known(halfThree.Value);
        }
        catch
        {
            got = new Named("bubbled");
        }
        int minus;
        try
        {
            minus = Known(Optional.Of<int>(Positive(0)));
        }
        catch
        {
            minus = -1;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Known(Optional.Of<Named>(new Named("n"))).Name} {got.Name} {Known(Optional.Of<int>(2))} {minus}"));
        IReadOnlyList<Optional<int>> someInts = Listed.CreateReadOnlyList<Optional<int>>(Optional<int>.None, Optional.Of<int>(2));
        IReadOnlyList<Optional<string>> someStrs = Listed.CreateReadOnlyList<Optional<string>>(Optional.Of<string>("a"), Optional<string>.None);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Pick(1, someInts)} {Pick("b", someStrs)} {Relay(6)} {Relay("r")}"));
        string? fn(string s)
        {
            return s + "!";
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{TryMap(8, (int a3) => Optional.Of<int>(Halve(a3)))} {TryMap(3, (int a4) => Optional.Of<int>(Halve(a4)))} {TryMap("s", (string a5) => Optional.Of<string>(DropS(a5)))} {TryMap("t", (string a6) => Optional.Of<string>(fn(a6)))}"));
        Box<int> box = new Box<int>(4);
        IReadOnlyList<Optional<int>> all = box.All();
        string value1 = all.Count.ToString(CultureInfo.InvariantCulture) + " ";
        int? subject8 = Optional.ToNullable<int>(Listed.Get(all, 0));
        int? subject9 = Optional.ToNullable<int>(Listed.Get(all, 1));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{value1}{(subject8 == null ? -1 : subject8.Value)} {(subject9 == null ? -1 : subject9.Value)} {Size(new Box<string>("s"))} {Size(box)}"));
        KeyValuePair<int, Optional<string>> pair = PairUp(1, "x");
        string @string2 = pair.Key.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject10 = Optional.OrNull<string>(pair.Value);
        int? subject11 = Optional.ToNullable<int>(PairUp("k", 2).Value);
        console.Log(@string2 + (subject10 == null ? "none" : subject10) + " " + (subject11 == null ? -1 : subject11.Value).ToString(CultureInfo.InvariantCulture));
        IList<Optional<int>> built = new List<Optional<int>>();
        built.Add(Optional.Of<int>(1));
        Fill(built);
        IReadOnlyDictionary<string, Optional<int>> counts = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, Optional<int>>>(new KeyValuePair<string, Optional<int>>("a", Optional<int>.None), new KeyValuePair<string, Optional<int>>("b", Optional.Of<int>(3))));
        int second;
        int? subject12 = Optional.ToNullable<int>(Listed.Get(built, 1));
        second = subject12 == null ? -1 : subject12.Value;
        int third;
        int? subject13 = Optional.ToNullable<int>(Listed.Get(built, 2));
        third = subject13 == null ? -1 : subject13.Value;
        int gotA;
        int? subject14 = Optional.ToNullable<int>(Mapped.GetOrDefault(counts, "a", Optional.Of<int>(-1)));
        gotA = subject14 == null ? -2 : subject14.Value;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Compact(someInts).Count} {Listed.Get(Compact(someStrs), 0)} {built.Count} {second} {third} {Compact(Listed.ToReadOnlyList(built)).Count} {Total(counts)} {gotA}"));
        IHolder<Optional<int>> held = new Held<int>(1);
        IReadOnlyList<IHolder<Optional<int>>> holders = Listed.CreateReadOnlyList<IHolder<Optional<int>>>(new Held<int>(4), new IntBox(5), new Empty<int>(), new Deep<int>(6));
        IMid<Optional<int>> mid = new Deep<int>(7);
        IHolder<Optional<int>> deep = new Deep<int>(8);
        IHolder<Optional<int>> nine = new Held<int>(9);
        int fromHeld;
        int? subject15 = Optional.ToNullable<int>(held.Get());
        fromHeld = subject15 == null ? 0 : subject15.Value;
        int fromMk;
        int? subject16 = Optional.ToNullable<int>(Mk().Get());
        fromMk = subject16 == null ? 0 : subject16.Value;
        int fromMid;
        int? subject17 = Optional.ToNullable<int>(((IHolder<Optional<int>>)mid).Get());
        fromMid = subject17 == null ? 0 : subject17.Value;
        int fromDeep;
        int? subject18 = Optional.ToNullable<int>(deep.Get());
        fromDeep = subject18 == null ? 0 : subject18.Value;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{fromHeld} {Take(new Held<int>(2))} {fromMk} {Listed.Join(holders, ",", (Func<IHolder<Optional<int>>, string>)Shown)} {fromMid} {fromDeep} {nine.Name()}"));
        IHolder<Optional<Named>> shelved = new Shelf<Named>(new Named("sh"));
        IHolder<Optional<string>> upped = Up(new Held<string>("w"));
        IValued<Optional<int>> valued = new IntCell(null);
        IntSink sink = new IntSink();
        ISink<Optional<int>> asSink = sink;
        asSink.Put(Optional<int>.None);
        bool wasNull = sink.Last == null;
        asSink.Put(Optional.Of<int>(5));
        IPile<int> stack = new Labeled<int>(1, 2);
        string shelf;
        string? subject19;
        Named? subject20 = Optional.OrNull<Named>(shelved.Get());
        subject19 = subject20 == null ? null : subject20.Name;
        shelf = subject19 == null ? "none" : subject19;
        string uppedOr;
        string? subject21 = Optional.OrNull<string>(upped.Get());
        uppedOr = subject21 == null ? "none" : subject21;
        int valuedOr;
        int? subject22 = Optional.ToNullable<int>(valued.Value);
        valuedOr = subject22 == null ? -1 : subject22.Value;
        int lastOr;
        int? subject23 = sink.Last;
        lastOr = subject23 == null ? -1 : subject23.Value;
        int top;
        int? subject24 = Optional.ToNullable<int>(Listed.Get(stack.All(), 0));
        top = subject24 == null ? -1 : subject24.Value;
        int below;
        int? subject25 = Optional.ToNullable<int>(Listed.Get(stack.All(), 1));
        below = subject25 == null ? -1 : subject25.Value;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{shelf} {uppedOr} {valuedOr} {(wasNull ? "true" : "false")} {lastOr}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{top} {below}"));
    }
}

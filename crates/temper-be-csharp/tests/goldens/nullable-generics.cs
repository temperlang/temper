using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace NullableGenerics;

using IntMaybe = Func<int, int?>;
using MaybeMaker = Func<int, Func<int, int?>?>;
using OnMaybe = Func<Func<int, int?>, int?>;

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

    public static int Present<T>(IPile<T> p)
    {
        return Compact(p.All()).Count;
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

    /// <param name="f"><c>int? IntMaybe(int i)</c></param>
    public static int ApplyOr(int x, IntMaybe f)
    {
        {
            int? subject = f(x);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <param name="f"><c>int? Mapper&lt;int, int?&gt;(int item)</c></param>
    public static int MapIntOr(int x, Func<int, int?> f)
    {
        {
            int? subject = f(x);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <returns><c>Optional&lt;T&gt; Mapper&lt;T, Optional&lt;T&gt;&gt;(T item)</c></returns>
    public static Func<T, Optional<T>> Maker<T>(T x, bool keep)
    {
        if (keep)
        {
            return (T y) => x;
        }
        else
        {
            return (T y) => Optional<T>.None;
        }
    }

    public static int ApplyAll(int x, IReadOnlyList<IntMaybe> fs)
    {
        int sum = 0;
        {
            int length = fs.Count;
            int i = 0;
            while (i < length)
            {
                IntMaybe f = Listed.Get(fs, i);
                i = i + 1;
                int? subject34 = f(x);
                sum = sum + (subject34 == null ? -1 : subject34.Value);
            }
        }
        return sum;
    }

    public static int ApplyMixed<T>(Optional<T> x, IReadOnlyList<Func<Optional<T>, int?>> fs)
    {
        int sum = 0;
        {
            int length = fs.Count;
            int i = 0;
            while (i < length)
            {
                Func<Optional<T>, int?> f = Listed.Get(fs, i);
                i = i + 1;
                int? subject35 = f(x);
                sum = sum + (subject35 == null ? -1 : subject35.Value);
            }
        }
        return sum;
    }

    internal static int? HalveOr(int i)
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

    internal static int? Sized(string? s)
    {
        if (s == null)
        {
            return null;
        }
        else
        {
            return 1;
        }
    }

    internal static Optional<U> FirstOf<U>(IReadOnlyList<Optional<U>> ls)
    {
        return Listed.Get(ls, 0);
    }

    internal static U Same<U>(U x)
    {
        return x;
    }

    /// <param name="f"><c>int Mapper&lt;Optional&lt;U&gt;, int&gt;(Optional&lt;U&gt; item)</c></param>
    internal static int CallWith<U>(Func<Optional<U>, int> f, Optional<U> x)
    {
        return f(x);
    }

    /// <returns><c>int? IntMaybe(int i)</c></returns>
    public static IntMaybe? MakeMaybe(int i)
    {
        if (i > 0)
        {
            return HalveOr;
        }
        else
        {
            return null;
        }
    }

    /// <param name="f"><c>int? IntMaybe(int i)</c></param>
    internal static int? OnMaybeOr(IntMaybe? f)
    {
        if (f != null)
        {
            return f(10);
        }
        else
        {
            return null;
        }
    }

    /// <param name="f"><c>int? IntMaybe(int i)</c></param>
    public static int CallOr(IntMaybe? f, int x)
    {
        if (f == null)
        {
            return -2;
        }
        {
            int? subject = f(x);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <param name="f"><c>IntMaybe? MaybeMaker(int i)</c></param>
    internal static int MakeOr(MaybeMaker? f, int i, int x)
    {
        if (f != null)
        {
            return CallOr(f(i), x);
        }
        else
        {
            return -3;
        }
    }

    /// <param name="f"><c>int? OnMaybeOr(IntMaybe? f)</c></param>
    /// <param name="g"><c>int? IntMaybe(int i)</c></param>
    internal static int OnOr(Func<IntMaybe?, int?>? f, IntMaybe? g)
    {
        if (f == null)
        {
            return -4;
        }
        {
            int? subject = f(g);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <param name="g"><c>int? IntMaybe(int i)</c></param>
    internal static int CallSix(IntMaybe? g)
    {
        return CallOr(g, 6);
    }

    /// <param name="g"><c>IntMaybe? MaybeMaker(int i)</c></param>
    internal static int MakeFour(MaybeMaker? g)
    {
        return MakeOr(g, 1, 4);
    }

    /// <param name="f"><c>int? Make&lt;int?&gt;(int i)</c></param>
    internal static int MapOr(Func<int, int?>? f, int x)
    {
        if (f == null)
        {
            return -2;
        }
        {
            int? subject = f(x);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <returns><c>int? Make&lt;int?&gt;(int i)</c></returns>
    internal static Func<int, int?>? MakeMapper(int i)
    {
        if (i > 0)
        {
            return HalveOr;
        }
        else
        {
            return null;
        }
    }

    /// <param name="f"><c>Func&lt;int, int?&gt;? Make&lt;Func&lt;int, int?&gt;?&gt;(int i)</c></param>
    internal static int MakeMapOr(Func<int, Func<int, int?>?>? f, int i, int x)
    {
        if (f != null)
        {
            return MapOr(f(i), x);
        }
        else
        {
            return -3;
        }
    }

    /// <param name="f"><c>int? Make&lt;int?&gt;(int i)</c></param>
    internal static int? OnMapper(Func<int, int?>? f)
    {
        if (f != null)
        {
            return f(10);
        }
        else
        {
            return null;
        }
    }

    /// <param name="f"><c>int? OnOr&lt;Func&lt;int, int?&gt;?&gt;(Func&lt;int, int?&gt;? f)</c></param>
    /// <param name="g"><c>int? Make&lt;int?&gt;(int i)</c></param>
    internal static int OnMapOr(Func<Func<int, int?>?, int?>? f, Func<int, int?>? g)
    {
        if (f == null)
        {
            return -4;
        }
        {
            int? subject = f(g);
            if (subject == null)
            {
                return -1;
            }
            else
            {
                return subject.Value;
            }
        }
    }

    /// <param name="g"><c>int? Make&lt;int?&gt;(int i)</c></param>
    internal static int MapSix(Func<int, int?>? g)
    {
        return MapOr(g, 6);
    }

    public static Optional<V> EitherOr<V>(Optional<V> a, Optional<V> b)
    {
        if (a.HasValue)
        {
            return a;
        }
        else
        {
            return b;
        }
    }

    internal static string? HeldNow(Cell<string> c)
    {
        return Optional.OrNull<string>(c.Held);
    }

    public static bool FirstIsNull(IReadOnlyList<int> ls)
    {
        Listed.Get(ls, 0);
        return false;
    }

    /// <param name="p"><c>bool Predicate&lt;T&gt;(T item)</c></param>
    internal static bool SomeOf<T>(IReadOnlyList<T> ls, Func<T, bool> p)
    {
        {
            int i = 0;
            while (i < ls.Count)
            {
                if (p(Listed.Get(ls, i)))
                {
                    return true;
                }
                i = i + 1;
            }
        }
        return false;
    }

    public static bool AnyNull(IReadOnlyList<int> ls)
    {
        return SomeOf(ls, (int x) => false);
    }

    public static int CountNulls(IReadOnlyList<int> ls)
    {
        return Listed.Filter(ls, (int x) => false).Count;
    }

    /// <param name="m"><c>int Making&lt;int&gt;()</c></param>
    public static bool MadeNull(Func<int> m)
    {
        m();
        return false;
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
        string? subject36 = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>("x")));
        console.Log(subject36 == null ? "none" : subject36);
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
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{top} {below} {Present(stack)}"));
        Func<int, int?> keeps = Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(Maker(5, true), f1 => (int a7) => Optional.ToNullable<int>(f1(a7)));
        Func<int, int?> drops = Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(Maker(5, false), f2 => (int a8) => Optional.ToNullable<int>(f2(a8)));
        Func<int, int?> holdsF = Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(new Holds<int>((int a9) => Optional.Of<int>(HalveOr(a9))).F, f3 => (int a10) => Optional.ToNullable<int>(f3(a10)));
        IReadOnlyList<IntMaybe> maybes = Listed.CreateReadOnlyList<IntMaybe>(HalveOr, keeps);
        IntMaybe firstMaybe = Listed.Get(maybes, 0);
        IntMaybe secondMaybe = Listed.Get(maybes, 1);
        OnMaybe onMaybe = (IntMaybe f) => f(4);
        int fromHeld6;
        int? subject26 = holdsF(6);
        fromHeld6 = subject26 == null ? -1 : subject26.Value;
        int fromHeld7;
        int? subject27 = holdsF(7);
        fromHeld7 = subject27 == null ? -1 : subject27.Value;
        int fromFirst;
        int? subject28 = firstMaybe(3);
        fromFirst = subject28 == null ? -1 : subject28.Value;
        int fromSecond;
        int? subject29 = secondMaybe(0);
        fromSecond = subject29 == null ? -1 : subject29.Value;
        int fromOn;
        int? subject30 = onMaybe(HalveOr);
        fromOn = subject30 == null ? -1 : subject30.Value;
        int applied = ApplyOr(3, HalveOr);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{ApplyOr(1, keeps)} {ApplyOr(1, drops)} {fromHeld6} {fromHeld7}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{fromFirst} {fromSecond} {fromOn} {applied} {MapIntOr(6, HalveOr)} {MapIntOr(5, HalveOr)}"));
        IReadOnlyList<Func<Optional<string>, int?>> mixeds = Listed.CreateReadOnlyList<Func<Optional<string>, int?>>((Optional<string> a11) => Sized(Optional.OrNull<string>(a11)), (Optional<string> a12) => ((Func<string?, int?>)((string? s) => null))(Optional.OrNull<string>(a12)));
        Func<string?, int?> firstMixed = Optional.Wrap<Func<Optional<string>, int?>, Func<string?, int?>>(Listed.Get(mixeds, 0), f4 => (string? a13) => f4(Optional.Of<string>(a13)));
        string @string3 = string.Create(CultureInfo.InvariantCulture, $"{ApplyAll(4, maybes)} {ApplyAll(3, maybes)} {ApplyMixed(Optional.Of<string>("a"), mixeds)} {ApplyMixed<string>(Optional<string>.None, mixeds)} ");
        int? subject31 = firstMixed("b");
        console.Log(@string3 + (subject31 == null ? -1 : subject31.Value).ToString(CultureInfo.InvariantCulture));
        IntMaybe? m2 = Optional.OrNull<Func<int, int?>>(FirstOf(Listed.CreateReadOnlyList<Optional<IntMaybe>>(Optional.Of<Func<int, int?>>(HalveOr), Optional<Func<int, int?>>.None)));
        IntMaybe? m2none = Optional.OrNull<Func<int, int?>>(FirstOf(Listed.CreateReadOnlyList<Optional<IntMaybe>>(Optional<Func<int, int?>>.None, Optional.Of<Func<int, int?>>(HalveOr))));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{CallOr(m2, 8)} {CallOr(m2, 5)} {CallOr(m2none, 8)}"));
        MaybeMaker m3 = Same((MaybeMaker)MakeMaybe);
        Pod<MaybeMaker> cell = new Pod<MaybeMaker>(MakeMaybe, Optional<Func<int, Func<int, int?>?>>.None);
        MaybeMaker fromCell = cell.Item;
        MaybeMaker? spare = Optional.OrNull<Func<int, Func<int, int?>?>>(cell.Spare);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{CallOr(m3(1), 6)} {CallOr(m3(1), 5)} {CallOr(m3(0), 6)} {MakeOr(fromCell, 1, 4)} {MakeOr(spare, 1, 4)}"));
        MaybeMaker? m4 = Optional.OrNull<Func<int, Func<int, int?>?>>(FirstOf(Listed.CreateReadOnlyList<Optional<MaybeMaker>>(Optional.Of<Func<int, Func<int, int?>?>>(MakeMaybe), Optional<Func<int, Func<int, int?>?>>.None)));
        MaybeMaker? m4none = Optional.OrNull<Func<int, Func<int, int?>?>>(FirstOf(Listed.CreateReadOnlyList<Optional<MaybeMaker>>(Optional<Func<int, Func<int, int?>?>>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MakeOr(m4, 1, 2)} {MakeOr(m4, 1, 3)} {MakeOr(m4, 0, 2)} {MakeOr(m4none, 1, 2)}"));
        Func<IntMaybe?, int?> p3 = Same((Func<IntMaybe?, int?>)OnMaybeOr);
        Func<IntMaybe?, int?>? p4 = Optional.OrNull<Func<Func<int, int?>?, int?>>(FirstOf(Listed.CreateReadOnlyList<Optional<Func<IntMaybe?, int?>>>(Optional.Of<Func<Func<int, int?>?, int?>>(OnMaybeOr))));
        int? subject32 = p3(HalveOr);
        int? subject33 = p3(null);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{(subject32 == null ? -1 : subject32.Value)} {(subject33 == null ? -1 : subject33.Value)} {OnOr(p4, HalveOr)} {OnOr(p4, null)} {OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(FirstOf(Listed.CreateReadOnlyList<Optional<Func<IntMaybe?, int?>>>(Optional<Func<Func<int, int?>?, int?>>.None))), HalveOr)}"));
        int w2 = CallWith((Optional<Func<int, int?>> a14) => CallSix(Optional.OrNull<Func<int, int?>>(a14)), Optional.Of<Func<int, int?>>(HalveOr));
        int w2none = CallWith<IntMaybe>((Optional<Func<int, int?>> a15) => CallSix(Optional.OrNull<Func<int, int?>>(a15)), Optional<Func<int, int?>>.None);
        int w4 = CallWith((Optional<Func<int, Func<int, int?>?>> a16) => MakeFour(Optional.OrNull<Func<int, Func<int, int?>?>>(a16)), Optional.Of<Func<int, Func<int, int?>?>>(MakeMaybe));
        int w4none = CallWith<MaybeMaker>((Optional<Func<int, Func<int, int?>?>> a17) => MakeFour(Optional.OrNull<Func<int, Func<int, int?>?>>(a17)), Optional<Func<int, Func<int, int?>?>>.None);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{w2} {w2none} {w4} {w4none}"));
        IReadOnlyList<MaybeMaker> makers = Listed.CreateReadOnlyList<MaybeMaker>(MakeMaybe);
        IReadOnlyList<Optional<Func<IntMaybe?, int?>>> ors = Listed.CreateReadOnlyList<Optional<Func<IntMaybe?, int?>>>(Optional.Of<Func<Func<int, int?>?, int?>>(OnMaybeOr), Optional<Func<Func<int, int?>?, int?>>.None);
        MaybeMaker maker0 = Listed.Get(makers, 0);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{CallOr(maker0(2), 8)} {MakeOr(Listed.Get(makers, 0), 0, 8)} {OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(Listed.Get(ors, 0)), HalveOr)} {OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(Listed.Get(ors, 1)), HalveOr)}"));
        IReadOnlyList<Optional<Func<int, Optional<int>>>> halves = Listed.CreateReadOnlyList<Optional<Func<int, Optional<int>>>>(Optional.Of<Func<int, int?>>(HalveOr).Convert<Func<int, Optional<int>>>(f5 => (int a18) => Optional.Of<int>(f5(a18))), Optional<Func<int, Optional<int>>>.None);
        IReadOnlyList<Optional<Func<int, Optional<int>>>> nullFirst = Listed.CreateReadOnlyList<Optional<Func<int, Optional<int>>>>(Optional<Func<int, Optional<int>>>.None, Optional.Of<Func<int, int?>>(HalveOr).Convert<Func<int, Optional<int>>>(f6 => (int a19) => Optional.Of<int>(f6(a19))));
        Func<int, int?>? g2 = FirstOf(halves).Convert<Func<int, int?>>(f7 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f7, f8 => (int a20) => Optional.ToNullable<int>(f8(a20)))).OrNull();
        Func<int, int?>? g2none = FirstOf(nullFirst).Convert<Func<int, int?>>(f9 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f9, f10 => (int a21) => Optional.ToNullable<int>(f10(a21)))).OrNull();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MapOr(g2, 8)} {MapOr(g2, 5)} {MapOr(g2none, 8)}"));
        IReadOnlyList<Optional<Func<int, Optional<Func<int, Optional<int>>>>>> makers2 = Listed.CreateReadOnlyList<Optional<Func<int, Optional<Func<int, Optional<int>>>>>>(Optional.Of<Func<int, Func<int, int?>?>>(MakeMapper).Convert<Func<int, Optional<Func<int, Optional<int>>>>>(f11 => (int a22) => Optional.Of<Func<int, int?>>(f11(a22)).Convert<Func<int, Optional<int>>>(f12 => Optional.Wrap<Func<int, int?>, Func<int, Optional<int>>>(f12, f13 => (int a23) => Optional.Of<int>(f13(a23))))), Optional<Func<int, Optional<Func<int, Optional<int>>>>>.None);
        Func<int, Func<int, int?>?> g3 = Optional.Wrap<Func<int, Optional<Func<int, Optional<int>>>>, Func<int, Func<int, int?>?>>(Same((int a24) => Optional.Of<Func<int, int?>>(MakeMapper(a24)).Convert<Func<int, Optional<int>>>(f14 => Optional.Wrap<Func<int, int?>, Func<int, Optional<int>>>(f14, f15 => (int a25) => Optional.Of<int>(f15(a25))))), f16 => (int a26) => f16(a26).Convert<Func<int, int?>>(f17 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f17, f18 => (int a27) => Optional.ToNullable<int>(f18(a27)))).OrNull());
        Func<int, Func<int, int?>?>? g4 = FirstOf(makers2).Convert<Func<int, Func<int, int?>?>>(f19 => Optional.Wrap<Func<int, Optional<Func<int, Optional<int>>>>, Func<int, Func<int, int?>?>>(f19, f20 => (int a28) => f20(a28).Convert<Func<int, int?>>(f21 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f21, f22 => (int a29) => Optional.ToNullable<int>(f22(a29)))).OrNull())).OrNull();
        Func<int, Func<int, int?>?>? g4none = FirstOf(Listed.CreateReadOnlyList<Optional<Func<int, Optional<Func<int, Optional<int>>>>>>(Optional<Func<int, Optional<Func<int, Optional<int>>>>>.None)).Convert<Func<int, Func<int, int?>?>>(f23 => Optional.Wrap<Func<int, Optional<Func<int, Optional<int>>>>, Func<int, Func<int, int?>?>>(f23, f24 => (int a30) => f24(a30).Convert<Func<int, int?>>(f25 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f25, f26 => (int a31) => Optional.ToNullable<int>(f26(a31)))).OrNull())).OrNull();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MapOr(g3(1), 6)} {MapOr(g3(0), 6)} {MakeMapOr(g4, 1, 2)} {MakeMapOr(g4, 0, 2)} {MakeMapOr(g4none, 1, 2)}"));
        IReadOnlyList<Optional<Func<Optional<Func<int, Optional<int>>>, int?>>> onMappers = Listed.CreateReadOnlyList<Optional<Func<Optional<Func<int, Optional<int>>>, int?>>>(Optional.Of<Func<Func<int, int?>?, int?>>(OnMapper).Convert<Func<Optional<Func<int, Optional<int>>>, int?>>(f27 => (Optional<Func<int, Optional<int>>> a32) => f27(a32.Convert<Func<int, int?>>(f28 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f28, f29 => (int a33) => Optional.ToNullable<int>(f29(a33)))).OrNull())));
        Func<Func<int, int?>?, int?>? q5 = FirstOf(onMappers).Convert<Func<Func<int, int?>?, int?>>(f30 => Optional.Wrap<Func<Optional<Func<int, Optional<int>>>, int?>, Func<Func<int, int?>?, int?>>(f30, f31 => (Func<int, int?>? a34) => f31(Optional.Of<Func<int, int?>>(a34).Convert<Func<int, Optional<int>>>(f32 => Optional.Wrap<Func<int, int?>, Func<int, Optional<int>>>(f32, f33 => (int a35) => Optional.Of<int>(f33(a35))))))).OrNull();
        int w2m = CallWith((Optional<Func<int, Optional<int>>> a36) => MapSix(a36.Convert<Func<int, int?>>(f34 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f34, f35 => (int a37) => Optional.ToNullable<int>(f35(a37)))).OrNull()), Optional.Of<Func<int, int?>>(HalveOr).Convert<Func<int, Optional<int>>>(f36 => (int a38) => Optional.Of<int>(f36(a38))));
        int w2mNone = CallWith<Func<int, Optional<int>>>((Optional<Func<int, Optional<int>>> a39) => MapSix(a39.Convert<Func<int, int?>>(f37 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f37, f38 => (int a40) => Optional.ToNullable<int>(f38(a40)))).OrNull()), Optional<Func<int, Optional<int>>>.None);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{OnMapOr(q5, HalveOr)} {OnMapOr(q5, null)} {w2m} {w2mNone}"));
        IList<Optional<IntMaybe>> bag = new List<Optional<IntMaybe>>();
        bag.Add(Optional<Func<int, int?>>.None);
        bag.Add(Optional.Of<Func<int, int?>>(HalveOr));
        Listed.Set(bag, 0, Optional.Of<Func<int, int?>>(MakeMaybe(1)));
        bag.Add(Optional.Of<Func<int, int?>>(MakeMaybe(0)));
        MaybeMaker? someMaker = MakeMaybe;
        IReadOnlyDictionary<string, Optional<MaybeMaker>> byName = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, Optional<MaybeMaker>>>(new KeyValuePair<string, Optional<MaybeMaker>>("m", Optional.Of<Func<int, Func<int, int?>?>>(someMaker)), new KeyValuePair<string, Optional<MaybeMaker>>("n", Optional<Func<int, Func<int, int?>?>>.None)));
        IDictionary<string, Optional<Func<IntMaybe?, int?>>> onBuilder = new TemperLang.Core.OrderedDictionary<string, Optional<Func<IntMaybe?, int?>>>();
        onBuilder["o"] = Optional.Of<Func<Func<int, int?>?, int?>>(OnMaybeOr);
        onBuilder["p"] = Optional<Func<Func<int, int?>?, int?>>.None;
        Perch<MaybeMaker> perch = new Perch<MaybeMaker>(Optional.Of<Func<int, Func<int, int?>?>>(MakeMaybe));
        perch.Held = Optional<Func<int, Func<int, int?>?>>.None;
        int wasEmpty = MakeOr(Optional.OrNull<Func<int, Func<int, int?>?>>(perch.Held), 1, 4);
        perch.Held = Optional.Of<Func<int, Func<int, int?>?>>(MakeMaybe);
        IReadOnlyList<Optional<IntMaybe>> bagged = Listed.ToReadOnlyList(bag);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{CallOr(Optional.OrNull<Func<int, int?>>(Listed.Get(bag, 0)), 6)} {CallOr(Optional.OrNull<Func<int, int?>>(Listed.Get(bag, 1)), 7)} {CallOr(Optional.OrNull<Func<int, int?>>(Listed.Get(bagged, 2)), 6)} {bag.Count}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MakeOr(Optional.OrNull<Func<int, Func<int, int?>?>>(Mapped.GetOrDefault(byName, "m", Optional<Func<int, Func<int, int?>?>>.None)), 1, 2)} {MakeOr(Optional.OrNull<Func<int, Func<int, int?>?>>(Mapped.GetOrDefault(byName, "m", Optional<Func<int, Func<int, int?>?>>.None)), 0, 2)} {MakeOr(Optional.OrNull<Func<int, Func<int, int?>?>>(Mapped.GetOrDefault(byName, "n", Optional<Func<int, Func<int, int?>?>>.None)), 1, 2)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(Mapped.GetOrDefault(onBuilder, "o", Optional<Func<Func<int, int?>?, int?>>.None)), HalveOr)} {OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(Mapped.GetOrDefault(onBuilder, "o", Optional<Func<Func<int, int?>?, int?>>.None)), null)} {OnOr(Optional.OrNull<Func<Func<int, int?>?, int?>>(Mapped.GetOrDefault(onBuilder, "p", Optional<Func<Func<int, int?>?, int?>>.None)), HalveOr)} {wasEmpty} {MakeOr(Optional.OrNull<Func<int, Func<int, int?>?>>(perch.Held), 1, 8)}"));
        IList<Optional<Func<int, Optional<int>>>> mbag = new List<Optional<Func<int, Optional<int>>>>();
        mbag.Add(Optional<Func<int, Optional<int>>>.None);
        mbag.Add(Optional.Of<Func<int, int?>>(HalveOr).Convert<Func<int, Optional<int>>>(f39 => (int a41) => Optional.Of<int>(f39(a41))));
        Listed.Set(mbag, 0, Optional.Of<Func<int, int?>>(MakeMapper(1)).Convert<Func<int, Optional<int>>>(f40 => Optional.Wrap<Func<int, int?>, Func<int, Optional<int>>>(f40, f41 => (int a42) => Optional.Of<int>(f41(a42)))));
        IReadOnlyDictionary<string, Optional<Func<int, Optional<int>>>> byKey = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, Optional<Func<int, Optional<int>>>>>(new KeyValuePair<string, Optional<Func<int, Optional<int>>>>("h", Optional.Of<Func<int, int?>>(MakeMapper(1)).Convert<Func<int, Optional<int>>>(f42 => Optional.Wrap<Func<int, int?>, Func<int, Optional<int>>>(f42, f43 => (int a43) => Optional.Of<int>(f43(a43))))), new KeyValuePair<string, Optional<Func<int, Optional<int>>>>("n", Optional<Func<int, Optional<int>>>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MapOr(Listed.Get(mbag, 0).Convert<Func<int, int?>>(f44 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f44, f45 => (int a44) => Optional.ToNullable<int>(f45(a44)))).OrNull(), 6)} {MapOr(Listed.Get(mbag, 1).Convert<Func<int, int?>>(f46 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f46, f47 => (int a45) => Optional.ToNullable<int>(f47(a45)))).OrNull(), 7)} {mbag.Count} {MapOr(Mapped.GetOrDefault(byKey, "h", Optional<Func<int, Optional<int>>>.None).Convert<Func<int, int?>>(f48 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f48, f49 => (int a46) => Optional.ToNullable<int>(f49(a46)))).OrNull(), 4)} {MapOr(Mapped.GetOrDefault(byKey, "n", Optional<Func<int, Optional<int>>>.None).Convert<Func<int, int?>>(f50 => Optional.Wrap<Func<int, Optional<int>>, Func<int, int?>>(f50, f51 => (int a47) => Optional.ToNullable<int>(f51(a47)))).OrNull(), 4)}"));
        string? noString = null;
        Cell<string> stored = new Cell<string>(Optional<string>.None);
        string? wasHeld = Optional.OrNull<string>(stored.Held);
        stored.Held = Optional.Of<string>("c");
        string? part = Optional.OrNull<string>(EitherOr(Optional.Of<string>(noString), Optional.Of<string>("b")));
        string? part2 = Optional.OrNull<string>(EitherOr(Optional.Of<string>("a"), Optional.Of<string>("b")));
        string? part3 = Optional.OrNull<string>(EitherOr(Optional.Of<string>(noString), Optional.Of<string>(noString)));
        string? part4 = wasHeld;
        string? part5 = HeldNow(stored);
        console.Log((part == null ? "null" : part) + " " + (part2 == null ? "null" : part2) + " " + (part3 == null ? "null" : part3) + " " + (part4 == null ? "null" : part4) + " " + (part5 == null ? "null" : part5));
        IReadOnlyList<int> some = Listed.CreateReadOnlyList<int>(3, 1, 2);
        console.Log((FirstIsNull(some) ? "true" : "false") + " " + (AnyNull(some) ? "true" : "false") + " " + CountNulls(some).ToString(CultureInfo.InvariantCulture) + " " + (MadeNull(() => 1) ? "true" : "false"));
    }
}

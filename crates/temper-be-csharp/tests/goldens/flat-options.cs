using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace FlatOptions;

public static class FlatOptionsGlobal
{
    internal static readonly ILoggingConsole console;

    internal static Optional<U> FirstOrNull<U>(IReadOnlyList<U> ls)
    {
        if (ls.Count == 0)
        {
            return Optional<U>.None;
        }
        else
        {
            return Listed.Get(ls, 0);
        }
    }

    internal static string NotNull<U>(U u)
        where U : Named
    {
        return (true ? "true" : "false") + " " + (false ? "true" : "false");
    }

    internal static string NameOr<U>(U u, U fallback)
        where U : Named
    {
        return u.Name;
    }

    internal static string? NameOf<U>(U u)
        where U : Named
    {
        {
            return u.Name;
        }
    }

    internal static string NameOrElse<U>(U u, string fallback)
        where U : Named
    {
        string subject = u.Name;
        return subject == null ? fallback : subject;
    }

    internal static string Branched<U>(U u)
        where U : Named
    {
        string s = u.Name;
        {
            s = s + ".";
        }
        {
            s = s + "!";
        }
        while (true)
        {
            return s + "~";
        }
    }

    internal static string Checked<U>(U u, U o)
    {
        return (true ? "true" : "false") + " " + (false ? "true" : "false") + " " + (false ? "true" : "false");
    }

    internal static string HeldName<U>(U u)
        where U : Named
    {
        string name = u.Name;
        bool? empty = name == null ? null : (bool?)(name.Length == 0);
        return (name != null ? "true" : "false") + " " + (empty == null || empty.Value ? "true" : "false") + " " + u.Name;
    }

    internal static string KeptName<U>(U u, string fallback)
        where U : Named
    {
        string? declared = u.Name;
        string? changing = u.Name;
        if (fallback == "x")
        {
            changing = null;
        }
        string first = declared == null ? fallback : declared;
        string? part1 = changing == null ? fallback : changing;
        return first + " " + (part1 == null ? "null" : part1);
    }

    internal static string Guarded(string s)
    {
        if (s == null)
        {
            return "was null";
        }
        else
        {
            return s;
        }
    }

    internal static int SumOr(int i, int j)
    {
        {
            return i;
        }
    }

    internal static int Counted()
    {
        console.Log("counted");
        return 1;
    }

    internal static bool IsCounted()
    {
        Counted();
        return true;
    }

    internal static bool Yes()
    {
        console.Log("yes");
        return true;
    }

    internal static bool No()
    {
        console.Log("no");
        return false;
    }

    internal static bool OrCounted()
    {
        if (Yes())
        {
            return true;
        }
        else
        {
            Counted();
            return true;
        }
    }

    internal static bool AndCounted()
    {
        if (No())
        {
            Counted();
            return false;
        }
        else
        {
            return false;
        }
    }

    internal static int CountedPast(int n)
    {
        int i = 0;
        while (true)
        {
            Counted();
            i = i + 1;
            if (i > n)
            {
                return i * 2;
            }
        }
    }

    internal static string Indexed(string s, int si)
    {
        int sio = si;
        return (false ? "true" : "false") + " " + (true ? "true" : "false") + " " + StringUtil.CountBetween(s, si, s.Length).ToString(CultureInfo.InvariantCulture);
    }

    internal static string Reads(Named n, int i, long l, double f, bool b)
    {
        return (n.Name == null ? "true" : "false") + " " + (false ? "true" : "false") + " " + (true ? "true" : "false") + " " + (false ? "true" : "false") + " " + (true ? "true" : "false") + " " + (false ? "true" : "false") + " " + (true ? "true" : "false") + " " + (false ? "true" : "false");
    }

    internal static int Looped(int i, double f)
    {
        int n = 0;
        n = n + 2;
        Counted();
        Counted();
        return n;
    }

    internal static Optional<V> EitherOr<V>(Optional<V> a, Optional<V> b)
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

    internal static bool IsNull<V>(Optional<V> x)
    {
        return !x.HasValue;
    }

    internal static Optional<V> OrElse<V>(Optional<V> x, Optional<V> y)
    {
        {
            if (!x.HasValue)
            {
                return y;
            }
            else
            {
                return x;
            }
        }
    }

    internal static U FirstNonNull<U, T>(IReadOnlyList<Optional<T>> ls)
        where T : U
    {
        {
            int length = ls.Count;
            int i = 0;
            while (i < length)
            {
                Optional<T> el = Listed.Get(ls, i);
                i = i + 1;
                if (el.HasValue)
                {
                    return el.Value;
                }
            }
        }
        Environment.FailFast("panic");
        throw new InvalidOperationException();
    }

    internal static string Describe<V>(V? v)
        where V : class, ITitled, ISized
    {
        if (v != null)
        {
            return ((ITitled)v).Title() + ": " + ((ISized)v).Size().ToString(CultureInfo.InvariantCulture);
        }
        else
        {
            return "none";
        }
    }

    internal static string DescribeBoth<W, V>(V? v)
        where W : class, ITitled
        where V : class, W, ISized
    {
        if (v != null)
        {
            return ((ITitled)v).Title() + " " + ((ISized)v).Size().ToString(CultureInfo.InvariantCulture);
        }
        else
        {
            return "none";
        }
    }

    internal static string ThroughA<A, B>(B b)
        where A : class, ITitled, ISized
        where B : A
    {
        return ((ITitled)b).Title() + " " + ((ISized)b).Size().ToString(CultureInfo.InvariantCulture);
    }

    internal static string After<W, V>(V? v)
        where W : class, ITitled
        where V : class, ISized, W
    {
        if (v != null)
        {
            return ((ISized)v).Size().ToString(CultureInfo.InvariantCulture) + " " + ((ITitled)v).Title();
        }
        else
        {
            return "none";
        }
    }

    internal static string Label<U>(U u)
        where U : class, ISized, ILabeled
    {
        return ((ILabeled)u).ToString();
    }

    internal static string LabelVia<U, W>(W w)
        where U : class, ISized, ILabeled
        where W : U
    {
        return ((ILabeled)w).ToString();
    }

    internal static string MaybeLabel<V>(V? v)
        where V : class, ISized, ILabeled
    {
        return v == null ? "null" : ((ILabeled)v).ToString();
    }

    internal static IReadOnlyList<T> Chain<T, W, X>(T t, W w, X x)
        where W : T
        where X : W
    {
        return Listed.CreateReadOnlyList<T>(t, w, x);
    }

    internal static IReadOnlyList<T> Forward<X, W, T>(X x, W w, T t)
        where X : W
        where W : T
    {
        return Listed.CreateReadOnlyList<T>(t, w, x);
    }

    internal static int Sides<S, T, W>(S s, T t, W w)
        where W : S, T
    {
        IReadOnlyList<S> ss = Listed.CreateReadOnlyList<S>(s, w);
        IReadOnlyList<T> ts = Listed.CreateReadOnlyList<T>(t, w);
        return ss.Count + ts.Count;
    }

    internal static string OrNull(string? w)
    {
        {
            if (w == null)
            {
                return "null";
            }
            else
            {
                return w;
            }
        }
    }

    /// <param name="make"><c>IEnumerable&lt;T&gt; Supplier&lt;IEnumerable&lt;T&gt;&gt;()</c></param>
    internal static IEnumerable<T> Generated<T>(Func<IEnumerable<T>> make)
    {
        return make();
    }

    internal static IEnumerable<Optional<string>> MaybeWords()
    {
        IEnumerable<Optional<string>> fnSteps1()
        {
            IReadOnlyList<Optional<string>> words = Listed.CreateReadOnlyList<Optional<string>>(Optional<string>.None, Optional.Of<string>("a"));
            {
                int i = 0;
                while (i < words.Count)
                {
                    yield return Listed.Get(words, i);
                    i = i + 1;
                }
            }
        }
        IGenerator<Optional<string>> fn()
        {
            return Core.AdaptGenerator<Optional<string>>(fnSteps1);
        }
        return Generated((Func<IEnumerable<Optional<string>>>)fn);
    }

    internal static string Stepped(IGeneratorResult<Optional<string>> r)
    {
        if (r is ValueResult<Optional<string>>)
        {
            {
                string? subject = Optional.OrNull<string>(((ValueResult<Optional<string>>)r).Value);
                if (subject == null)
                {
                    return "null";
                }
                else
                {
                    return subject;
                }
            }
        }
        else
        {
            return "done";
        }
    }

    internal static U Loud<U>(U u, string what)
        where U : Named
    {
        console.Log(what);
        return u;
    }

    internal static string Folded<U>(U u)
        where U : Named
    {
        bool a;
        Loud(u, "subject");
        a = true;
        string b = u.Name;
        string c;
        string subject;
        U subject2 = Loud(u, "chain");
        subject = subject2.Name;
        c = subject == null ? Loud(u, "never").Name : subject;
        return (a ? "true" : "false") + " " + b + " " + c;
    }

    internal static string ShownLoud<U>(U u, bool b)
        where U : Named
    {
        string @string1 = (b ? "true" : "false") + " ";
        string subject1;
        U subject2 = Loud(u, "shown");
        subject1 = subject2.Name;
        return @string1 + (subject1 == null ? "none" : subject1);
    }

    internal static IReadOnlyList<T> ListOf2<T>(T a, T b)
    {
        return Listed.CreateReadOnlyList<T>(a, b);
    }

    internal static T LastOf<T>(IReadOnlyList<T> ls)
    {
        T last = Listed.Get(ls, ls.Count - 1);
        return last;
    }

    internal static T Identity<T>(T t)
    {
        return t;
    }

    internal static T Relay<T>(T t)
    {
        return Identity(Identity(t));
    }

    internal static Optional<V> WithDefault<V>(Optional<V> x, Optional<V> y = default)
    {
        Optional<V> y2 = y.HasValue ? y.Value : x;
        return y2;
    }

    internal static IReadOnlyList<U> PairWith<U>(U x, Optional<U> y = default)
    {
        U y2 = y.HasValue ? y.Value : x;
        return Listed.CreateReadOnlyList<U>(x, y2);
    }

    internal static U MaybeWith<U>(U x, Optional<U> y = default)
    {
        {
            if (!y.HasValue)
            {
                return x;
            }
            else
            {
                return y.Value;
            }
        }
    }

    internal static U Ignoring<U>(U x, Optional<U> y = default)
    {
        return x;
    }

    internal static int? MaybeInt(int n)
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

    internal static int? Logged(int? i, string what)
    {
        console.Log(what);
        return i;
    }

    internal static string Radixed(int n)
    {
        int? maybeInt = MaybeInt(n);
        return maybeInt == null ? 5.ToString(CultureInfo.InvariantCulture) : Core.ConvertToString(5, maybeInt.Value);
    }

    internal static IReadOnlyList<int>? MaybeList(int n)
    {
        if (n > 0)
        {
            return Listed.CreateReadOnlyList<int>(8);
        }
        else
        {
            return null;
        }
    }

    internal static string Added(int n)
    {
        IList<int> b = new List<int>();
        b.Add(1);
        b.Add(2);
        Listed.Add(b, 9, MaybeInt(n));
        int? subject38 = Logged(7, "value");
        Listed.Add(b, subject38 == null ? 0 : subject38.Value, Logged(null, "at"));
        Listed.Splice(b, 1, 0, MaybeList(n));
        return Listed.Join(Listed.ToReadOnlyList(b), ",", (int i) => i.ToString(CultureInfo.InvariantCulture));
    }

    internal static string Spliced(int at, int count, int adding)
    {
        IList<int> b = new List<int>();
        b.Add(1);
        b.Add(2);
        b.Add(3);
        IReadOnlyList<int> removed = Listed.Splice(b, MaybeInt(at), MaybeInt(count), MaybeList(adding));
        string joined = Listed.Join(Listed.ToReadOnlyList(b), ",", (int i) => i.ToString(CultureInfo.InvariantCulture));
        return joined + "/" + removed.Count.ToString(CultureInfo.InvariantCulture);
    }

    internal static int? MaybeStart(string s, int n)
    {
        if (n > 0)
        {
            return StringUtil.Next(s, 0);
        }
        else
        {
            return null;
        }
    }

    internal static double? MaybeTolerance(int n)
    {
        if (n > 0)
        {
            return 0.1;
        }
        else
        {
            return null;
        }
    }

    internal static string? MaybeName(int n)
    {
        if (n > 0)
        {
            return "flat";
        }
        else
        {
            return null;
        }
    }

    internal static string Others(int n)
    {
        string? name = MaybeName(n);
        (name == null ? Support.Logging.LoggingConsoleFactory.CreateConsole("FlatOptions") : Support.Logging.LoggingConsoleFactory.CreateConsole(name)).Log("named " + (name == null ? "none" : name));
        IList<int> b = new List<int>();
        b.Add(1);
        Listed.AddAll(b, Listed.CreateReadOnlyList<int>(5, 6), MaybeInt(n));
        long big = (long)255;
        string r64;
        int? value = MaybeInt(n * 16);
        r64 = value == null ? big.ToString(CultureInfo.InvariantCulture) : Core.ConvertToString(big, value.Value);
        int p32;
        try
        {
            int? int32 = MaybeInt(n * 2);
            p32 = int32 == null ? Core.ToInt("11") : Core.ToInt("11", int32.Value);
        }
        catch
        {
            p32 = -1;
        }
        long p64;
        try
        {
            int? maybeInt = MaybeInt(n * 2);
            p64 = maybeInt == null ? Core.ToInt64("11") : Core.ToInt64("11", maybeInt.Value);
        }
        catch
        {
            p64 = big;
        }
        string s = "abab";
        int found;
        int? maybeStart = MaybeStart(s, n);
        found = maybeStart == null ? StringUtil.IndexOf(s, "a") : StringUtil.IndexOf(s, "a", maybeStart.Value);
        int at = found >= 0 ? StringUtil.CountBetween(s, 0, found) : -1;
        bool near = Float64.Near(1.0, 1.05, MaybeTolerance(n), MaybeTolerance(n - 1));
        return string.Create(CultureInfo.InvariantCulture, $"{Listed.Join(Listed.ToReadOnlyList(b), ",", (int i) => i.ToString(CultureInfo.InvariantCulture))} {r64} {p32} {p64} {at} {(near ? "true" : "false")}");
    }

    internal static int? EitherInt(int? a, int? b)
    {
        {
            if (a == null)
            {
                return b;
            }
            else
            {
                return a;
            }
        }
    }

    internal static Optional<V> Lookup<V>(IReadOnlyDictionary<string, Optional<V>> m, string k, Optional<V> fallback)
    {
        return Mapped.GetOrDefault(m, k, fallback);
    }

    /// <param name="p"><c>Optional&lt;V&gt; Pick&lt;V&gt;(Optional&lt;V&gt; a, Optional&lt;V&gt; b)</c></param>
    internal static Optional<V> Picked<V>(Func<Optional<V>, Optional<V>, Optional<V>> p, Optional<V> a, Optional<V> b)
    {
        return p(a, b);
    }

    internal static string NameHeld<W>(IHolder<Optional<W>> h)
        where W : Named
    {
        {
            string? subject;
            W? subject2 = Optional.OrNull<W>(h.Get());
            subject = subject2 == null ? null : subject2.Name;
            if (subject == null)
            {
                return "none";
            }
            else
            {
                return subject;
            }
        }
    }

    internal static string SourceName<V>(ISource<V> s)
        where V : Named
    {
        {
            string? subject;
            V? subject2 = s.Get();
            subject = subject2 == null ? null : subject2.Name;
            if (subject == null)
            {
                return "none";
            }
            else
            {
                return subject;
            }
        }
    }

    internal static Optional<U> UpFormal<U, W>(Optional<W> w)
        where W : U
    {
        return Optional.Up<W, U>(w);
    }

    internal static Optional<V> UpNullableFormal<V, W>(Optional<W> w)
        where W : V
    {
        return Optional.Up<W, V>(w);
    }

    internal static ITitled? UpTitled<W, U>(Optional<U> u)
        where W : class, ITitled
        where U : W
    {
        return (ITitled?)u.ToObject();
    }

    internal static void SetSeven(ISlot<Optional<int>> s)
    {
        s.Value = Optional.Of<int>(7);
    }

    /// <param name="f"><c>Optional&lt;U&gt; Mapper&lt;U, Optional&lt;U&gt;&gt;(U item)</c></param>
    /// <returns><c>Optional&lt;U&gt; Mapper&lt;U, Optional&lt;U&gt;&gt;(U item)</c></returns>
    internal static Func<U, Optional<U>> Same<U>(Func<U, Optional<U>> f)
    {
        return f;
    }

    static FlatOptionsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("FlatOptions");
        string? part13 = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>()));
        string? part2 = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>("foo")));
        console.Log((part13 == null ? "null" : part13) + " " + (part2 == null ? "null" : part2));
        IReadOnlyList<Named> noNameds = Listed.CreateReadOnlyList<Named>();
        Named? oneNamed = Optional.OrNull<Named>(FirstOrNull(Listed.CreateReadOnlyList<Named>(new Named("n"))));
        string? subject39;
        Named? subject2 = Optional.OrNull<Named>(FirstOrNull(noNameds));
        subject39 = subject2 == null ? null : subject2.Name;
        string? subject3 = oneNamed == null ? null : oneNamed.Name;
        int? subject4 = Optional.ToNullable<int>(FirstOrNull(Listed.CreateReadOnlyList<int>(3)));
        console.Log((subject39 == null ? "none" : subject39) + " " + (subject3 == null ? "none" : subject3) + " " + (subject4 == null ? -1 : subject4.Value).ToString(CultureInfo.InvariantCulture));
        string @string9 = NotNull(new Named("n")) + " " + NameOr(new Named("o"), new Named("p")) + " ";
        string? subject5 = NameOf(new Named("q"));
        console.Log(@string9 + (subject5 == null ? "none" : subject5) + " " + NameOrElse(new Named("r"), "s"));
        console.Log(Branched(new Named("b")));
        console.Log((new Keep<int>(1).Has() ? "true" : "false") + " " + new Keep<int>(1).Or(2).ToString(CultureInfo.InvariantCulture) + " " + Checked(1, 2) + " " + Checked(true, false) + " " + Checked(1.5, 2.5));
        console.Log(HeldName(new Named("t")) + " " + KeptName(new Named("v"), "v") + " " + KeptName(new Named("w"), "x"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Guarded("g")} {SumOr(1, 2)} {(IsCounted() ? "true" : "false")} {(OrCounted() ? "true" : "false")} {(AndCounted() ? "true" : "false")} {CountedPast(1)}"));
        console.Log(Indexed("ab", 0) + " " + Reads(new Named("r"), 1, 2L, 2.5, true) + " " + Looped(1, 1.5).ToString(CultureInfo.InvariantCulture));
        string? part3 = Optional.OrNull<string>(EitherOr<string>(Optional<string>.None, Optional.Of<string>("b")));
        string? part4 = Optional.OrNull<string>(EitherOr(Optional.Of<string>("a"), Optional.Of<string>("b")));
        int? subject6 = Optional.ToNullable<int>(EitherOr<int>(Optional<int>.None, Optional<int>.None));
        console.Log((part3 == null ? "null" : part3) + " " + (part4 == null ? "null" : part4) + " " + (subject6 == null ? -1 : subject6.Value).ToString(CultureInfo.InvariantCulture));
        console.Log((IsNull<string>(Optional<string>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<string>("a")) ? "true" : "false") + " " + (IsNull(Optional.Of<string>("a")) ? "true" : "false"));
        console.Log((IsNull<int>(Optional<int>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<int>(1)) ? "true" : "false") + " " + (IsNull(Optional.Of<int>(1)) ? "true" : "false"));
        console.Log((IsNull<Named>(Optional<Named>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<Named>(new Named("n"))) ? "true" : "false"));
        string? subject7 = Optional.OrNull<string>(OrElse<string>(Optional<string>.None, Optional.Of<string>("y")));
        string? part5 = Optional.OrNull<string>(OrElse(Optional.Of<string>("x"), Optional.Of<string>("y")));
        int? subject8 = Optional.ToNullable<int>(OrElse<int>(Optional<int>.None, Optional.Of<int>(2)));
        console.Log((subject7 == null ? "null" : subject7) + " " + (part5 == null ? "null" : part5) + " " + (subject8 == null ? -1 : subject8.Value).ToString(CultureInfo.InvariantCulture));
        console.Log("firstNonNull: " + FirstNonNull<string, string>(Listed.CreateReadOnlyList<Optional<string>>(Optional<string>.None, Optional<string>.None, Optional.Of<string>("foo"), Optional.Of<string>("bar"))));
        IReadOnlyList<Optional<int>> maybeInts = Listed.CreateReadOnlyList<Optional<int>>(Optional<int>.None, Optional.Of<int>(4));
        console.Log((FirstNonNull<int, int>(maybeInts) + 1).ToString(CultureInfo.InvariantCulture) + " " + FirstNonNull<Named, Named>(Listed.CreateReadOnlyList<Optional<Named>>(Optional.Of<Named>(new Named("m")))).Name);
        console.Log(Describe(new Crate()) + " " + Describe<Crate>(null) + " " + DescribeBoth<Crate, Crate>(new Crate()));
        console.Log(ThroughA<Crate, Crate>(new Crate()) + " " + After<Crate, Crate>(new Crate()) + " " + After<Crate, Crate>(null));
        console.Log(Label(new Tin()) + " " + LabelVia<Tin, Tin>(new Tin()) + " " + MaybeLabel<Tin>(null) + " " + MaybeLabel(new Tin()));
        int? noInt = null;
        IReadOnlyList<Optional<int>> chained = Chain(Optional.Of<int>(noInt), Optional.Of<int>(1), Optional.Of<int>(2));
        IReadOnlyList<Optional<int>> forwards = Forward(Optional.Of<int>(3), Optional.Of<int>(4), Optional.Of<int>(noInt));
        int written = Sides(Optional.Of<int>(noInt), Optional.Of<int>(noInt), Optional.Of<int>(5));
        int inferred = Sides(Optional.Of<int>(noInt), Optional.Of<int>(noInt), Optional.Of<int>(6));
        int nulled = Sides<Optional<int>, Optional<int>, Optional<int>>(Optional<int>.None, Optional.Of<int>(noInt), Optional.Of<int>(7));
        string value1 = chained.Count.ToString(CultureInfo.InvariantCulture) + " ";
        int? subject9 = Optional.ToNullable<int>(Listed.Get(chained, 0));
        int? subject10 = Optional.ToNullable<int>(Listed.Get(forwards, 2));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{value1}{(subject9 == null ? -1 : subject9.Value)} {(subject10 == null ? -1 : subject10.Value)} {written} {inferred} {nulled}"));
        IReadOnlyList<Optional<string>> words = Listed.CreateReadOnlyList<Optional<string>>(Optional.Of<string>("a"), Optional<string>.None, Optional.Of<string>("c"));
        string? fn(string? w)
        {
            if (w == null)
            {
                return null;
            }
            else
            {
                return w + "!";
            }
        }
        IReadOnlyList<Optional<string>> marked = Listed.Map(words, (Optional<string> a1) => Optional.Of<string>(fn(Optional.OrNull<string>(a1))));
        string shown = Listed.Join(marked, ",", (Optional<string> a2) => OrNull(Optional.OrNull<string>(a2)));
        string? noWord = null;
        string? fn2(string? acc, string? w)
        {
            {
                if (w == null)
                {
                    return acc;
                }
                else
                {
                    return w;
                }
            }
        }
        string? lastWord = Optional.OrNull<string>(Listed.ReduceFrom(words, Optional.Of<string>(noWord), (Optional<string> a3, Optional<string> a4) => Optional.Of<string>(fn2(Optional.OrNull<string>(a3), Optional.OrNull<string>(a4)))));
        bool fn3(string? w)
        {
            return w != null;
        }
        IReadOnlyList<Optional<string>> present = Listed.Filter(words, (Optional<string> a5) => fn3(Optional.OrNull<string>(a5)));
        console.Log(shown + " " + (lastWord == null ? "null" : lastWord) + " " + present.Count.ToString(CultureInfo.InvariantCulture) + " " + FirstNonNull<string, string>(marked));
        IEnumerable<Optional<string>> steps = MaybeWords();
        string step1 = Stepped(Core.GeneratorNext(steps));
        string step2 = Stepped(Core.GeneratorNext(steps));
        string step3 = Stepped(Core.GeneratorNext(steps));
        console.Log(step1 + " " + step2 + " " + step3);
        console.Log(Folded(new Named("n")));
        console.Log(ShownLoud(new Named("s"), true));
        IReadOnlyList<Optional<string>> maybes = ListOf2<Optional<string>>(Optional<string>.None, Optional.Of<string>("a"));
        string @string2 = maybes.Count.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject11 = Optional.OrNull<string>(LastOf(maybes));
        int? subject12 = Optional.ToNullable<int>(LastOf(ListOf2<Optional<int>>(Optional.Of<int>(1), Optional<int>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string2}{(subject11 == null ? "null" : subject11)} {(subject12 == null ? -1 : subject12.Value)} {LastOf(ListOf2(2, 3))}"));
        IReadOnlyList<Tuple<object?>> empties = ListOf2(Core.Empty(), Core.Empty());
        Tuple<object?>? maybeEmpty = Optional.OrNull<Tuple<object?>>(EitherOr<Tuple<object?>>(Optional<Tuple<object?>>.None, Optional.Of<Tuple<object?>>(Core.Empty())));
        console.Log(empties.Count.ToString(CultureInfo.InvariantCulture) + " " + (maybeEmpty != null ? "true" : "false") + " " + (Optional.OrNull<Tuple<object?>>(FirstOrNull(Listed.CreateReadOnlyList<Tuple<object?>>())) == null ? "true" : "false") + " " + (IsNull(Optional.Of<Tuple<object?>>(Core.Empty())) ? "true" : "false"));
        IReadOnlyList<Optional<string>> firsts = ListOf2(FirstOrNull(Listed.CreateReadOnlyList<string>("p")), FirstOrNull(Listed.CreateReadOnlyList<string>()));
        string @string3 = firsts.Count.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject13 = Optional.OrNull<string>(Relay(Listed.Get(firsts, 0)));
        string? subject14 = Optional.OrNull<string>(Relay(Listed.Get(firsts, 1)));
        console.Log(@string3 + (subject13 == null ? "null" : subject13) + " " + (subject14 == null ? "null" : subject14) + " " + (Optional.OrNull<string>(Listed.Get(firsts, 1)) == null ? "true" : "false"));
        string? subject15 = Optional.OrNull<string>(EitherOr(FirstOrNull(Listed.CreateReadOnlyList<string>()), FirstOrNull(Listed.CreateReadOnlyList<string>("q"))));
        console.Log(subject15 == null ? "null" : subject15);
        Box<Optional<string>> boxed = new Box<Optional<string>>(Optional<string>.None);
        Box<Optional<string>> innerBox = new Box<Optional<string>>(FirstOrNull(Listed.CreateReadOnlyList<string>("r")));
        Box<Box<Optional<string>>> boxedBox = new Box<Box<Optional<string>>>(innerBox);
        string? subject16 = Optional.OrNull<string>(boxed.Get());
        string? subject17 = Optional.OrNull<string>(boxedBox.Get().Get());
        console.Log((subject16 == null ? "null" : subject16) + " " + (subject17 == null ? "null" : subject17));
        string? noString = null;
        string? subject18 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a"), Optional.Of<string>(noString)));
        string? subject19 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a"), Optional.Of<string>("b")));
        string? subject20 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a")));
        console.Log((subject18 == null ? "null" : subject18) + " " + (subject19 == null ? "null" : subject19) + " " + (subject20 == null ? "null" : subject20));
        int? subject21 = Optional.ToNullable<int>(WithDefault<int>(Optional.Of<int>(1), Optional<int>.None));
        string? subject22 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("c")));
        console.Log((subject21 == null ? -1 : subject21.Value).ToString(CultureInfo.InvariantCulture) + " " + (subject22 == null ? "null" : subject22));
        IReadOnlyList<string> dd = PairWith("d");
        IReadOnlyList<string> de = PairWith("d", Optional.Of<string>("e"));
        IReadOnlyList<string> df = PairWith<string>("f", Optional<string>.None);
        IReadOnlyList<string> dg = PairWith("f", Optional.Of<string>(noString));
        string @string4 = Listed.Get(dd, 0) + Listed.Get(dd, 1) + " " + Listed.Get(de, 0) + Listed.Get(de, 1) + " " + Listed.Get(df, 0) + Listed.Get(df, 1) + " " + Listed.Get(dg, 0) + Listed.Get(dg, 1) + " ";
        string? subject23 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("v"), Optional.Of<string>(noString)));
        console.Log(@string4 + (subject23 == null ? "null" : subject23));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{MaybeWith("g")} {MaybeWith("g", Optional.Of<string>("h"))} {MaybeWith<int>(1, Optional<int>.None)} {Ignoring("i")} {Ignoring(2, Optional.Of<int>(3))}"));
        string @string5 = Radixed(0) + " " + Radixed(2) + " ";
        int int321;
        int? subject24 = Logged(5, "receiver");
        int321 = subject24 == null ? 0 : subject24.Value;
        int? logged = Logged(null, "radix");
        console.Log(@string5 + (logged == null ? int321.ToString(CultureInfo.InvariantCulture) : Core.ConvertToString(int321, logged.Value)));
        console.Log(Added(0) + " " + Added(1));
        console.Log(Spliced(1, -1, 1) + " " + Spliced(-1, 1, 1) + " " + Spliced(1, 1, -1) + " " + Spliced(2, 0, 1));
        console.Log(Others(0) + " " + Others(1));
        IReadOnlyList<Cell<int>> cells = Listed.CreateReadOnlyList<Cell<int>>(new Cell<int>(Optional<int>.None), new Cell<int>(Optional.Of<int>(1)));
        Listed.Get(cells, 0).Held = Optional<int>.None;
        int? old = Optional.ToNullable<int>(Listed.Get(cells, 1).Swap(Optional<int>.None));
        int? fn4(Cell<int> c)
        {
            return Optional.ToNullable<int>(c.Held);
        }
        IReadOnlyList<Optional<int>> heldNow = Listed.Map(cells, (Cell<int> a6) => Optional.Of<int>(fn4(a6)));
        string @string6 = (old == null ? -1 : old.Value).ToString(CultureInfo.InvariantCulture) + " ";
        int? subject25 = Optional.ToNullable<int>(Listed.Get(cells, 1).Held);
        int? subject26 = EitherInt(null, 3);
        int? subject27 = Optional.ToNullable<int>(LastOf(ListOf2<Optional<int>>(Optional.Of<int>(2), Optional<int>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string6}{(subject25 == null ? -1 : subject25.Value)} {heldNow.Count} {(subject26 == null ? -1 : subject26.Value)} {(subject27 == null ? -1 : subject27.Value)}"));
        IReadOnlyDictionary<string, Optional<string>> byKey = Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, Optional<string>>>(new KeyValuePair<string, Optional<string>>("a", Optional<string>.None), new KeyValuePair<string, Optional<string>>("b", Optional.Of<string>("x"))));
        string? fromA = Optional.OrNull<string>(Lookup(byKey, "a", Optional.Of<string>("f")));
        string? fromB = Optional.OrNull<string>(Lookup<string>(byKey, "b", Optional<string>.None));
        string? fromC = Optional.OrNull<string>(Lookup(byKey, "c", Optional.Of<string>("f")));
        string? fn5(string? a, string? b)
        {
            {
                if (a == null)
                {
                    return b;
                }
                else
                {
                    return a;
                }
            }
        }
        Func<string?, string?, string?> firstOf = fn5;
        string? picked1 = Optional.OrNull<string>(Picked<string>(Optional.Wrap<Func<string?, string?, string?>, Func<Optional<string>, Optional<string>, Optional<string>>>(firstOf, f1 => (Optional<string> a7, Optional<string> a8) => Optional.Of<string>(f1(Optional.OrNull<string>(a7), Optional.OrNull<string>(a8)))), Optional<string>.None, Optional.Of<string>("y")));
        string? picked2 = Optional.OrNull<string>(Picked<string>(Optional.Wrap<Func<string?, string?, string?>, Func<Optional<string>, Optional<string>, Optional<string>>>(firstOf, f2 => (Optional<string> a9, Optional<string> a10) => Optional.Of<string>(f2(Optional.OrNull<string>(a9), Optional.OrNull<string>(a10)))), Optional.Of<string>("z"), Optional<string>.None));
        string? picked3 = Optional.OrNull<string>(Picked<string>(Optional.Wrap<Func<string?, string?, string?>, Func<Optional<string>, Optional<string>, Optional<string>>>(firstOf, f3 => (Optional<string> a11, Optional<string> a12) => Optional.Of<string>(f3(Optional.OrNull<string>(a11), Optional.OrNull<string>(a12)))), Optional<string>.None, Optional<string>.None));
        string? part6 = fromA;
        string? part7 = fromB;
        string? part8 = fromC;
        string? part9 = picked1;
        string? part10 = picked2;
        string? part11 = picked3;
        console.Log((part6 == null ? "null" : part6) + " " + (part7 == null ? "null" : part7) + " " + (part8 == null ? "null" : part8) + " " + (part9 == null ? "null" : part9) + " " + (part10 == null ? "null" : part10) + " " + (part11 == null ? "null" : part11));
        console.Log(NameHeld(new C5<Named>(null)) + " " + NameHeld(new C5<Named>(new Named("w"))) + " " + NameHeld(new C5<Named>(new Named("v"))));
        ISource<Named> fixedNone = new Fixed(null);
        ISource<Named> fixedA = new Fixed(new Named("a"));
        console.Log(SourceName(fixedNone) + " " + SourceName(fixedA) + " " + fixedNone.Put(null) + " " + fixedA.Put(new Named("b")));
        Picker picker = new Picker();
        string @string7 = SourceName(new Passing<Named>(null)) + " " + SourceName(new Passing<Named>(new Named("c"))) + " ";
        int? subject28 = Optional.ToNullable<int>(picker.Pick<int>(Optional<int>.None, Optional.Of<int>(1)));
        string? part12 = Optional.OrNull<string>(picker.Pick(Optional.Of<string>("d"), Optional.Of<string>("e")));
        console.Log(@string7 + (subject28 == null ? -1 : subject28.Value).ToString(CultureInfo.InvariantCulture) + " " + (part12 == null ? "null" : part12));
        ITitled? noTitled = UpTitled<Crate, Crate>(Optional<Crate>.None);
        ITitled? titled = UpTitled<Crate, Crate>(Optional.Of<Crate>(new Crate()));
        int? subject29 = Optional.ToNullable<int>(UpFormal<int, int>(Optional<int>.None));
        int? subject30 = Optional.ToNullable<int>(UpFormal<int, int>(Optional.Of<int>(2)));
        int? subject31 = Optional.ToNullable<int>(UpNullableFormal<int, int>(Optional<int>.None));
        int? subject32 = Optional.ToNullable<int>(UpNullableFormal<int, int>(Optional.Of<int>(3)));
        string? subject33 = titled == null ? null : titled.Title();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{(subject29 == null ? -1 : subject29.Value)} {(subject30 == null ? -1 : subject30.Value)} {(subject31 == null ? -1 : subject31.Value)} {(subject32 == null ? -1 : subject32.Value)} {(noTitled == null ? "true" : "false")} {(subject33 == null ? "-" : subject33)}"));
        ISlot<Optional<int>> slot = new IntSlot(1);
        int? nextInt = Optional.ToNullable<int>(slot.Value) == null ? (int?)1 : null;
        slot.Value = Optional.Of<int>(nextInt);
        int slotted;
        int? subject34 = Optional.ToNullable<int>(slot.Value);
        slotted = subject34 == null ? -1 : subject34.Value;
        SetSeven(slot);
        string? fn6(string s)
        {
            if (s.Length == 0)
            {
                return null;
            }
            else
            {
                return s + "!";
            }
        }
        Func<string, string?> shout = fn6;
        {
            int i = 0;
            while (i < 200000)
            {
                shout = Optional.Wrap<Func<string, Optional<string>>, Func<string, string?>>(Same(Optional.Wrap<Func<string, string?>, Func<string, Optional<string>>>(shout, f4 => (string a13) => Optional.Of<string>(f4(a13)))), f5 => (string a14) => Optional.OrNull<string>(f5(a14)));
                i = i + 1;
            }
        }
        string @string8 = slotted.ToString(CultureInfo.InvariantCulture) + " ";
        int? subject35 = Optional.ToNullable<int>(slot.Value);
        string? subject36 = shout("a");
        string? subject37 = shout("");
        console.Log(@string8 + (subject35 == null ? -1 : subject35.Value).ToString(CultureInfo.InvariantCulture) + " " + (subject36 == null ? "null" : subject36) + " " + (subject37 == null ? "null" : subject37));
        IReadOnlyList<Optional<string>> nothing = Listed.CreateReadOnlyList<Optional<string>>(Optional<string>.None);
        console.Log("before");
        console.Log(FirstNonNull<string, string>(nothing));
        console.Log("after");
    }
}

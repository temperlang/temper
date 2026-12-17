using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace FlatOptions;

public static class FlatOptionsGlobal
{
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

    internal static bool SameTin<U>(Tin tin, U u)
        where U : Tin
    {
        return tin.Eq(u);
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

    static FlatOptionsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("FlatOptions");
        string? part = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>()));
        string? part2 = Optional.OrNull<string>(FirstOrNull(Listed.CreateReadOnlyList<string>("foo")));
        console.Log((part == null ? "null" : part) + " " + (part2 == null ? "null" : part2));
        IReadOnlyList<Named> noNameds = Listed.CreateReadOnlyList<Named>();
        Named? oneNamed = Optional.OrNull<Named>(FirstOrNull(Listed.CreateReadOnlyList<Named>(new Named("n"))));
        string? subject;
        Named? subject2 = Optional.OrNull<Named>(FirstOrNull(noNameds));
        subject = subject2 == null ? null : subject2.Name;
        string? subject3 = oneNamed == null ? null : oneNamed.Name;
        int? subject4 = Optional.ToNullable<int>(FirstOrNull(Listed.CreateReadOnlyList<int>(3)));
        console.Log((subject == null ? "none" : subject) + " " + (subject3 == null ? "none" : subject3) + " " + (subject4 == null ? -1 : subject4.Value).ToString(CultureInfo.InvariantCulture));
        string? part3 = Optional.OrNull<string>(EitherOr<string>(Optional<string>.None, Optional.Of<string>("b")));
        string? part4 = Optional.OrNull<string>(EitherOr(Optional.Of<string>("a"), Optional.Of<string>("b")));
        int? subject5 = Optional.ToNullable<int>(EitherOr<int>(Optional<int>.None, Optional<int>.None));
        console.Log((part3 == null ? "null" : part3) + " " + (part4 == null ? "null" : part4) + " " + (subject5 == null ? -1 : subject5.Value).ToString(CultureInfo.InvariantCulture));
        console.Log((IsNull<string>(Optional<string>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<string>("a")) ? "true" : "false") + " " + (IsNull(Optional.Of<string>("a")) ? "true" : "false"));
        console.Log((IsNull<int>(Optional<int>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<int>(1)) ? "true" : "false") + " " + (IsNull(Optional.Of<int>(1)) ? "true" : "false"));
        console.Log((IsNull<Named>(Optional<Named>.None) ? "true" : "false") + " " + (IsNull(Optional.Of<Named>(new Named("n"))) ? "true" : "false"));
        string? subject6 = Optional.OrNull<string>(OrElse<string>(Optional<string>.None, Optional.Of<string>("y")));
        string? part5 = Optional.OrNull<string>(OrElse(Optional.Of<string>("x"), Optional.Of<string>("y")));
        int? subject7 = Optional.ToNullable<int>(OrElse<int>(Optional<int>.None, Optional.Of<int>(2)));
        console.Log((subject6 == null ? "null" : subject6) + " " + (part5 == null ? "null" : part5) + " " + (subject7 == null ? -1 : subject7.Value).ToString(CultureInfo.InvariantCulture));
        console.Log("firstNonNull: " + FirstNonNull<string, string>(Listed.CreateReadOnlyList<Optional<string>>(Optional<string>.None, Optional<string>.None, Optional.Of<string>("foo"), Optional.Of<string>("bar"))));
        IReadOnlyList<Optional<int>> maybeInts = Listed.CreateReadOnlyList<Optional<int>>(Optional<int>.None, Optional.Of<int>(4));
        console.Log((FirstNonNull<int, int>(maybeInts) + 1).ToString(CultureInfo.InvariantCulture) + " " + FirstNonNull<Named, Named>(Listed.CreateReadOnlyList<Optional<Named>>(Optional.Of<Named>(new Named("m")))).Name);
        console.Log(Describe(new Crate()) + " " + Describe<Crate>(null) + " " + DescribeBoth<Crate, Crate>(new Crate()));
        console.Log(Label(new Tin()) + " " + LabelVia<Tin, Tin>(new Tin()) + " " + MaybeLabel<Tin>(null) + " " + MaybeLabel(new Tin()) + " " + (SameTin(new Tin(), new Tin()) ? "true" : "false"));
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
        IReadOnlyList<Optional<string>> maybes = ListOf2<Optional<string>>(Optional<string>.None, Optional.Of<string>("a"));
        string @string = maybes.Count.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject8 = Optional.OrNull<string>(LastOf(maybes));
        int? subject9 = Optional.ToNullable<int>(LastOf(ListOf2<Optional<int>>(Optional.Of<int>(1), Optional<int>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string}{(subject8 == null ? "null" : subject8)} {(subject9 == null ? -1 : subject9.Value)} {LastOf(ListOf2(2, 3))}"));
        IReadOnlyList<Tuple<object?>> empties = ListOf2(Core.Empty(), Core.Empty());
        Tuple<object?>? maybeEmpty = Optional.OrNull<Tuple<object?>>(EitherOr<Tuple<object?>>(Optional<Tuple<object?>>.None, Optional.Of<Tuple<object?>>(Core.Empty())));
        console.Log(empties.Count.ToString(CultureInfo.InvariantCulture) + " " + (maybeEmpty != null ? "true" : "false") + " " + (Optional.OrNull<Tuple<object?>>(FirstOrNull(Listed.CreateReadOnlyList<Tuple<object?>>())) == null ? "true" : "false") + " " + (IsNull(Optional.Of<Tuple<object?>>(Core.Empty())) ? "true" : "false"));
        IReadOnlyList<Optional<string>> firsts = ListOf2(FirstOrNull(Listed.CreateReadOnlyList<string>("p")), FirstOrNull(Listed.CreateReadOnlyList<string>()));
        string value = firsts.Count.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject10 = Optional.OrNull<string>(Relay(Listed.Get(firsts, 0)));
        string? subject11 = Optional.OrNull<string>(Relay(Listed.Get(firsts, 1)));
        console.Log(value + (subject10 == null ? "null" : subject10) + " " + (subject11 == null ? "null" : subject11) + " " + (Optional.OrNull<string>(Listed.Get(firsts, 1)) == null ? "true" : "false"));
        string? subject12 = Optional.OrNull<string>(EitherOr(FirstOrNull(Listed.CreateReadOnlyList<string>()), FirstOrNull(Listed.CreateReadOnlyList<string>("q"))));
        console.Log(subject12 == null ? "null" : subject12);
        Box<Optional<string>> boxed = new Box<Optional<string>>(Optional<string>.None);
        Box<Optional<string>> innerBox = new Box<Optional<string>>(FirstOrNull(Listed.CreateReadOnlyList<string>("r")));
        Box<Box<Optional<string>>> boxedBox = new Box<Box<Optional<string>>>(innerBox);
        string? subject13 = Optional.OrNull<string>(boxed.Get());
        string? subject14 = Optional.OrNull<string>(boxedBox.Get().Get());
        console.Log((subject13 == null ? "null" : subject13) + " " + (subject14 == null ? "null" : subject14));
        string? noString = null;
        string? subject15 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a"), Optional.Of<string>(noString)));
        string? subject16 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a"), Optional.Of<string>("b")));
        string? subject17 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("a")));
        console.Log((subject15 == null ? "null" : subject15) + " " + (subject16 == null ? "null" : subject16) + " " + (subject17 == null ? "null" : subject17));
        int? subject18 = Optional.ToNullable<int>(WithDefault<int>(Optional.Of<int>(1), Optional<int>.None));
        string? subject19 = Optional.OrNull<string>(WithDefault(Optional.Of<string>("c")));
        console.Log((subject18 == null ? -1 : subject18.Value).ToString(CultureInfo.InvariantCulture) + " " + (subject19 == null ? "null" : subject19));
        IReadOnlyList<string> dd = PairWith("d");
        IReadOnlyList<string> de = PairWith("d", Optional.Of<string>("e"));
        console.Log(Listed.Get(dd, 0) + Listed.Get(dd, 1) + " " + Listed.Get(de, 0) + Listed.Get(de, 1));
        IReadOnlyList<Cell<int>> cells = Listed.CreateReadOnlyList<Cell<int>>(new Cell<int>(Optional.Of<int>(0)), new Cell<int>(Optional.Of<int>(1)));
        Listed.Get(cells, 0).Held = Optional<int>.None;
        int? old = Optional.ToNullable<int>(Listed.Get(cells, 1).Swap(Optional<int>.None));
        int? fn4(Cell<int> c)
        {
            return Optional.ToNullable<int>(c.Held);
        }
        IReadOnlyList<Optional<int>> heldNow = Listed.Map(cells, (Cell<int> a6) => Optional.Of<int>(fn4(a6)));
        string @string2 = (old == null ? -1 : old.Value).ToString(CultureInfo.InvariantCulture) + " ";
        int? subject20 = Optional.ToNullable<int>(Listed.Get(cells, 1).Held);
        int? subject21 = EitherInt(null, 3);
        int? subject22 = Optional.ToNullable<int>(LastOf(ListOf2<Optional<int>>(Optional.Of<int>(2), Optional<int>.None)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string2}{(subject20 == null ? -1 : subject20.Value)} {heldNow.Count} {(subject21 == null ? -1 : subject21.Value)} {(subject22 == null ? -1 : subject22.Value)}"));
        IReadOnlyList<Optional<string>> nothing = Listed.CreateReadOnlyList<Optional<string>>(Optional<string>.None);
        console.Log("before");
        console.Log(FirstNonNull<string, string>(nothing));
        console.Log("after");
    }
}

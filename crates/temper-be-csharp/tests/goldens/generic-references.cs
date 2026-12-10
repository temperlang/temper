using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;
using IntLift = System.Func<System.Func<int, int>, int>;
using IntOp = System.Func<int, int>;

namespace GenericReferences;

public static class GenericReferencesGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly Func<int, int> ofInt;

    public static T Identity<T>(T x)
    {
        return x;
    }

    public static bool IsPresent<T>(Optional<T> x)
    {
        return x.HasValue;
    }

    internal static KeyValuePair<A, B> PairOf<A, B>(A a, B b)
    {
        return new KeyValuePair<A, B>(a, b);
    }

    public static IReadOnlyList<T> Single<T>(T x)
    {
        return Listed.CreateReadOnlyList<T>(x);
    }

    public static IReadOnlyList<T> Nothing<T>()
    {
        return Listed.CreateReadOnlyList<T>();
    }

    /// <param name="f"><c>int IntOp(int x)</c></param>
    internal static int Apply(IntOp f, int x)
    {
        return f(x);
    }

    /// <param name="f"><c>T Mapper&lt;T, T&gt;(T item)</c></param>
    internal static T Twice<T>(Func<T, T> f, T x)
    {
        return f(f(x));
    }

    /// <returns><c>T Mapper&lt;T, T&gt;(T item)</c></returns>
    internal static Func<T, T> SameOf<T>()
    {
        return (T item) => Identity(item);
    }

    internal static IReadOnlyList<T> KeepAll<T>(IReadOnlyList<T> xs)
    {
        Func<T, T> f = (T item) => Identity(item);
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    internal static int OrLess(Func<int, int>? f, int x)
    {
        if (f != null)
        {
            return f(x);
        }
        else
        {
            return -1;
        }
    }

    internal static int Incr(int n)
    {
        return n + 1;
    }

    /// <param name="f"><c>int Mapper&lt;int, int&gt;(int item)</c></param>
    internal static int Lifted(Func<int, int> f, int x)
    {
        return f(x);
    }

    /// <returns><c>T Mapper&lt;T, T&gt;(T item)</c></returns>
    internal static Func<T, T>? MaybeOf<T>(bool keep)
    {
        if (keep)
        {
            return (T item) => Identity(item);
        }
        else
        {
            return null;
        }
    }

    internal static IReadOnlyList<Func<T, T>> AllOf<T>()
    {
        return Listed.CreateReadOnlyList<Func<T, T>>((T item) => Identity(item), (T item2) => Identity(item2));
    }

    internal static void NestedRoles()
    {
        Func<int, int> plus = Incr;
        IReadOnlyList<Func<int, int>> ops = Listed.CreateReadOnlyList<Func<int, int>>(plus, ofInt, Incr);
        Func<int, int> first = Listed.Get(ops, 0);
        IReadOnlyDictionary<string, Func<int, int>> byName = global::TemperLang.Core.Mapped.ConstructMap(Listed.CreateReadOnlyList<KeyValuePair<string, Func<int, int>>>(new KeyValuePair<string, Func<int, int>>("plus", plus), new KeyValuePair<string, Func<int, int>>("same", ofInt)));
        Func<int, int> fallback = global::TemperLang.Core.Mapped.GetOrDefault(byName, "none", plus);
        IReadOnlyList<Func<int, int>> fromList = AllOf<int>();
        Func<int, int>? maybeInt = MaybeOf<int>(true);
        Func<int, int>? noneInt = MaybeOf<int>(false);
        Func<int, int>? mine = plus;
        Pack<int> pack = new Pack<int>(Listed.CreateReadOnlyList<Func<int, int>>(plus), null);
        pack.Last = plus;
        Box<Func<int, int>> held = new Box<Func<int, int>>(plus);
        Cell<Func<int, int>> cell = new Cell<Func<int, int>>(ofInt);
        cell.Value = plus;
        Func<Func<int, int>, int> lift = (Func<int, int> f) => f(30);
        IntLift liftNamed = (Func<int, int> f2) => f2(31);
        Func<Func<int, int>> give = () => plus;
        IReadOnlyList<int> ones = Listed.ToReadOnlyList(Enumerable.Select(ops, (Func<int, int> f3) => f3(1)));
        int total = 0;
        {
            int length = ops.Count;
            int i = 0;
            while (i < length)
            {
                Func<int, int> f4 = Listed.Get(ops, i);
                i = i + 1;
                total = total + f4(2);
            }
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"nested {Listed.Get(ops, 1)(20)} {first(21)} {Lifted(Listed.Get(ops, 2), 22)} {(global::TemperLang.Core.Mapped.GetOrDefault(byName, "plus", ofInt)(23))} {fallback(24)} {Listed.Get(fromList, 0)(25)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"nested {OrLess(maybeInt, 26)} {OrLess(noneInt, 27)} {OrLess(mine, 28)} {Listed.Get(pack.Fs, 0)(29)} {OrLess(pack.Last, 30)} {held.Value(33)} {Lifted(held.Value, 34)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"nested {lift(plus)} {liftNamed(plus)} {give()(32)} {Listed.Join(ones, ",", (int n) => n.ToString(CultureInfo.InvariantCulture))} {total} {cell.Value(35)} {Listed.Get(Single(plus), 0)(40)}"));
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

    static GenericReferencesGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("GenericReferences");
        Func<string, string> m = (string item) => Identity(item);
        IntOp op = (int x) => Identity(x);
        Func<int, bool> present = (int item) => IsPresent(Optional.Of<int>(item));
        Func<string, int, KeyValuePair<string, int>> pairs2 = (string key, int value) => PairOf(key, value);
        Func<int, IReadOnlyList<int>> one = (int item) => Single(item);
        Func<IReadOnlyList<string>> none = () => Nothing<string>();
        Func<int, int> @explicit = (int item) => Identity(item);
        Func<int, int>? maybe = (int item) => Identity(item);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"lets {m("a")} {op(1)} {(present(2) ? "true" : "false")} {pairs2("k", 3).Key} {Listed.Get(one(4), 0)} {none().Count} {@explicit(5)} {OrLess(maybe, 6)}"));
        Holder holder = new Holder((int x) => Identity(x), (string x) => Identity(x));
        IReadOnlyList<IntOp> ops = Listed.CreateReadOnlyList<IntOp>((int x) => Identity(x), op);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"places {Apply((int x) => Identity(x), 7)} {holder.Op(8)} {holder.Same("h")} {Listed.Get(ops, 0)(9)} {SameOf<int>()(10)} {Twice((int item) => Identity(item), 11)}"));
        ofInt = SameOf<int>();
        Func<int, int> boxed = new Box<int>(4).SelfMapper();
        Twin<int> twin = new Twin<int>(ofInt);
        Func<int, int> fromField = twin.F;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"instantiated {ofInt(13)} {boxed(14)} {twin.F(15)} {fromField(16)} {Twice(SameOf<int>(), 17)} {FormatFloat64(new Box<double>(2.5).SelfMapper()(1.5))}"));
        IReadOnlyList<int> ns = Listed.CreateReadOnlyList<int>(1, 2, 3);
        IReadOnlyList<int> same = Listed.ToReadOnlyList(Enumerable.Select(ns, (int item) => Identity(item)));
        IReadOnlyList<string> kept = KeepAll(Listed.CreateReadOnlyList<string>("x", "y"));
        IReadOnlyList<Box<int>> wrapped = Listed.ToReadOnlyList(Enumerable.Select(ns, (int item) => Boxes.Wrap(item)));
        console.Log("generic calls " + Listed.Join(same, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + " " + Listed.Join(kept, ",", (string s) => s) + " " + Listed.Get(wrapped, 2).Value.ToString(CultureInfo.InvariantCulture));
        Func<string, string> s = (string x) => Identity(x);
        Func<string, string> back = s;
        Func<int, int> direct = (int arg0) => Identity(arg0);
        Func<bool, bool> inferred = (bool arg0) => Identity(arg0);
        console.Log("converted " + back("b") + " " + direct(12).ToString(CultureInfo.InvariantCulture) + " " + (inferred(true) ? "true" : "false"));
        Func<int, Box<int>> wrap = (int item) => Boxes.Wrap(item);
        Box<string> box = new Box<string>("v");
        Func<int, KeyValuePair<string, int>> pairs;
        Box<string> receiver = box;
        pairs = (int item) => receiver.PairWith(item);
        Func<bool, KeyValuePair<string, bool>> pairer = box.Pairer<bool>();
        console.Log(string.Create(CultureInfo.InvariantCulture, $"methods {wrap(13).Value} {Boxes.Wrap(14).Value} {pairs(15).Key}{pairs(15).Value} {box.PairWith(16).Value} {box.Mapped((string item) => Identity(item)).Value} {box.SelfMapper()("w")} {(pairer(true).Value ? "true" : "false")}"));
        NestedRoles();
    }
}

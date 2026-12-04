using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;
using IntOp = System.Func<int, int>;

namespace GenericReferences;

public static class GenericReferencesGlobal
{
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

    /// <param name="f"><c>IntOp</c>: called with x.</param>
    internal static int Apply(IntOp f, int x)
    {
        return f(x);
    }

    /// <param name="f"><c>Mapper&lt;T, T&gt;</c>: called with item.</param>
    internal static T Twice<T>(Func<T, T> f, T x)
    {
        return f(f(x));
    }

    internal static Func<T, T> SameOf<T>()
    {
        return (T item) => Identity(item);
    }

    internal static IReadOnlyList<T> KeepAll<T>(IReadOnlyList<T> xs)
    {
        Func<T, T> f = (T item) => Identity(item);
        return Listed.ToReadOnlyList(Enumerable.Select(xs, f));
    }

    /// <param name="f"><c>Mapper&lt;Int, Int&gt;</c>: called with item.</param>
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

    static GenericReferencesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("GenericReferences");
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
        Box<string> mapped = box.Mapped((string item) => Identity(item));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"methods {wrap(13).Value} {Boxes.Wrap(14).Value} {pairs(15).Key}{pairs(15).Value} {box.PairWith(16).Value} {mapped.Value} {box.SelfMapper()("w")} {(pairer(true).Value ? "true" : "false")}"));
    }
}

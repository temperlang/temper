using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace Spreads;

public static class SpreadsGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly Box a;
    internal static readonly int countedZero;
    internal static readonly string countedLabel;
    internal static volatile Box u;
    internal static readonly TaskCompletionSource<int> gate;

    internal static Box Grown(Box b)
    {
        return new Box(b.W + 1, b.H, b.Label);
    }

    internal static int AreaOf(ISized s)
    {
        return s.Area();
    }

    internal static int Said(string s, int n)
    {
        console.Log(s);
        return n;
    }

    internal static string Both(int x, Box b)
    {
        return x.ToString(CultureInfo.InvariantCulture) + " " + b.ToString();
    }

    internal static int Widths(Box b, int n)
    {
        Box t = b;
        {
            int i = 0;
            while (i < n)
            {
                Box spread = t;
                t = new Box(t.H, t.W + 1, spread.Label);
                i = i + 1;
            }
        }
        while (true)
        {
            Box spread1 = t;
            if (new Box(spread1.W, 1, spread1.Label).Area() >= 9)
            {
                break;
            }
            Box spread2 = t;
            t = new Box(t.W + 1, spread2.H, spread2.Label);
        }
        {
            int i = 0;
            while (i < 2)
            {
                Box spread = t;
                int arg = Said("h", t.W);
                int arg2 = Said("w", t.H);
                string? arg3 = spread.Label;
                t = new Box(arg2, arg, arg3);
                i = i + 1;
            }
        }
        if (t.W > 0)
        {
            Box b2 = new Box(b.W, b.H, "inner");
            console.Log(b2.ToString());
        }
        return t.W;
    }

    internal static Two<T> Swapped<T>(Two<T> t)
    {
        {
            Two<T> spread = t;
            return new Two<T>(t.Second, t.First);
        }
    }

    internal static IShape Doubled(IShape x)
    {
        IShape made;
        IShape shape;
        if (x is Circle)
        {
            Circle spread = (Circle)x;
            shape = new Circle(((Circle)x).R * 2);
        }
        else
        {
            Square square;
            if (x is Square)
            {
                Square spread = (Square)x;
                square = new Square(((Square)x).Side * 2);
            }
            else
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            shape = square;
        }
        made = shape;
        return made;
    }

    internal static int Size(IShape x)
    {
        int n;
        int int32;
        if (x is Circle)
        {
            int32 = ((Circle)x).R;
        }
        else
        {
            int value;
            if (x is Square)
            {
                value = ((Square)x).Side;
            }
            else
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            int32 = value;
        }
        n = int32;
        return n;
    }

    internal static Box Picked(bool c)
    {
        if (c)
        {
            return new Box(9, a.H, a.Label);
        }
        else
        {
            return a;
        }
    }

    /// <param name="f"><c>Box Mapper&lt;int, Box&gt;(int item)</c></param>
    internal static Box Applied(Func<int, Box> f)
    {
        return f(4);
    }

    internal static int Moved()
    {
        u = new Box(7, 7);
        return 0;
    }

    internal static int Checked(Box? maybe, object any)
    {
        int n = 0;
        if (maybe != null)
        {
            Box spread4 = maybe;
            n = n + new Box(1, spread4.H, spread4.Label).H;
        }
        if (any is Box)
        {
            Box spread5 = (Box)any;
            n = n + new Box(spread5.W, 2, spread5.Label).W;
        }
        return n;
    }

    internal static int Positive(int n)
    {
        if (n < 0)
        {
            return Core.Bubble<int>();
        }
        return n;
    }

    internal static Box Sized(Box b, int n)
    {
        return new Box(Positive(n), b.H, b.Label);
    }

    internal static int Jumped(bool c, Box b)
    {
        Box x;
        if (c)
        {
            x = b;
        }
        else
        {
            return 0;
        }
        Box y = new Box(5, x.H, x.Label);
        Box z;
        Box spread;
        if (c)
        {
            spread = b;
        }
        else
        {
            return 1;
        }
        z = new Box(spread.W, 6, spread.Label);
        return y.Area() + z.Area();
    }

    internal static int Looped(int n)
    {
        int sum = 0;
        {
            int i = 0;
            while (i < n)
            {
                Box x;
                if (i < 2)
                {
                    x = a;
                }
                else
                {
                    break;
                }
                Box y;
                Box spread;
                if (i < 2)
                {
                    spread = a;
                }
                else
                {
                    break;
                }
                y = new Box(spread.W, i, spread.Label);
                sum = sum + (new Box(i, x.H, x.Label).Area() + y.Area());
                i = i + 1;
            }
        }
        return sum;
    }

    internal static int Rescued(Box b, int n)
    {
        Box x;
        Box? held = null;
        try
        {
            held = Sized(b, n);
        }
        catch
        {
        }
        if (held == null)
        {
            return 0;
        }
        else
        {
            x = held;
        }
        return new Box(x.W, 2, x.Label).Area();
    }

    static SpreadsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Spreads");
        a = new Box(2, 3);
        Box b = Grown(a);
        console.Log(a.ToString() + " " + b.ToString() + " " + AreaOf(b).ToString(CultureInfo.InvariantCulture));
        console.Log(new Box(b.W, b.H, "named").ToString());
        bool wide = a.W > 1 && new Box(10, a.H, a.Label).Area() > 20;
        Two<int> p = new Two<int>(1, 2);
        Two<int> q = new Two<int>(p.First, 5);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{(wide ? "true" : "false")} {q.First} {q.Second}"));
        Box nested;
        Box spread = new Box(7, a.H, a.Label);
        nested = new Box(spread.W, 8, spread.Label);
        console.Log(Both(Said("one", 1), new Box(a.W, Said("two", 2), a.Label)));
        console.Log(nested.ToString() + " " + (a.W > 5 || new Box(Said("three", 3), a.H, a.Label).W == 3 ? "true" : "false"));
        console.Log(Widths(a, 3).ToString(CultureInfo.InvariantCulture));
        Step s = new Step(1, "s").Next().Next();
        Two<int> same = new Two<int>(q.First, q.Second);
        Two<string> words = new Two<string>("a", "b");
        Two<string> flipped = Swapped(words);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{s.N} {s.Tag} {same.First}{same.Second} {flipped.First}{flipped.Second}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Size(Doubled(new Circle(3)))} {Size(Doubled(new Square(5)))}"));
        Box made = Applied((int n) => new Box(a.W, n, a.Label));
        console.Log(Picked(true).ToString() + " " + Picked(false).ToString() + " " + made.ToString());
        Dial dial = new Dial(1, null);
        dial.Level = 4;
        Dial turned = new Dial(dial.Level, "m", dial.Twice);
        Mark mark = new Mark(null);
        Mark bigger = new Mark(mark.Note, 3);
        string @string = turned.Level.ToString(CultureInfo.InvariantCulture) + " ";
        string? subject3 = turned.Note;
        string? subject2 = bigger.Note;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string}{(subject3 == null ? "-" : subject3)} {turned.Twice} {(subject2 == null ? "-" : subject2)} {bigger.Size}"));
        countedZero = 0;
        countedLabel = "c";
        Counted counted;
        Counted spread2 = Counted.One();
        counted = new Counted(countedZero, spread2.Tag);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{counted.N} {counted.Tag} {countedLabel} {Counted.One().N}"));
        u = new Box(1, 1);
        Box kept;
        Box spread3 = u;
        kept = new Box(Moved(), spread3.H, spread3.Label);
        console.Log(kept.ToString() + " " + u.ToString() + " " + Checked(a, b).ToString(CultureInfo.InvariantCulture));
        int t1;
        try
        {
            t1 = Positive(-1);
        }
        catch
        {
            t1 = 0;
        }
        int t2;
        try
        {
            t2 = Positive(5);
        }
        catch
        {
            t2 = -1;
        }
        Box caught = new Box(t1, t2, a.Label);
        string value1 = caught.ToString() + " ";
        string t3;
        try
        {
            t3 = Sized(a, 4).ToString();
        }
        catch
        {
            t3 = "-";
        }
        console.Log(value1 + t3);
        string t4;
        try
        {
            Sized(a, -1);
            t4 = "sized";
        }
        catch
        {
            t4 = "bubbled";
        }
        console.Log(t4);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Jumped(true, a)} {Jumped(false, a)} {Looped(5)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Rescued(a, 4)} {Rescued(a, -1)}"));
        gate = new TaskCompletionSource<int>();
        IEnumerable<Tuple<object?>> fn2Steps1()
        {
            Box later;
            int arg = a.W;
            int arg2;
            {
                Task<int> promise1;
                try
                {
                    promise1 = gate.Task;
                }
                catch
                {
                    goto CATCH1;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
                try
                {
                    arg2 = promise1.Result;
                }
                catch
                {
                    goto CATCH1;
                }
                goto OK1;
                CATCH1: ;
                {
                    arg2 = -1;
                }
                OK1: ;
            }
            later = new Box(arg, arg2, "later");
            console.Log(later.ToString());
        }
        IGenerator<Tuple<object?>> fn2()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fn2Steps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
        global::TemperLang.Core.Async.CompletePromise(gate, 6);
    }
}

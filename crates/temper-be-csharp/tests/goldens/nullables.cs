using System.Globalization;
using TemperLang.Core;

namespace Nullables;

public static class NullablesGlobal
{
    internal static readonly ILoggingConsole console;

    public static string Describe(int? x)
    {
        if (x == null)
        {
            return "none";
        }
        return "some " + (x.Value + 1).ToString(CultureInfo.InvariantCulture);
    }

    public static string? FirstWord(string? s)
    {
        if (s != null && s != "")
        {
            return s;
        }
        else
        {
            return null;
        }
    }

    internal static bool Same(string? a, string? b)
    {
        return a == b;
    }

    internal static bool SameInt(int? a, int? b)
    {
        return a == b;
    }

    internal static int Parse(string s)
    {
        {
            int? subject = Core.ToInt(s);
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

    internal static int Halved(string s, int d)
    {
        int t;
        int? subject1 = Core.ToInt(s);
        if (subject1 == null)
        {
            return -1;
        }
        else
        {
            t = subject1.Value;
        }
        return Core.Div(t, d);
    }

    internal static int? Positive(int n)
    {
        if (n < 0)
        {
            return null;
        }
        return n;
    }

    internal static int Checked(int n)
    {
        {
            int? subject = Positive(n);
            if (subject == null)
            {
                throw Core.Panic("panic");
            }
            else
            {
                return subject.Value;
            }
        }
    }

    public static int Stops()
    {
        {
            throw Core.Panic("panic");
        }
    }

    internal static int OrZero(int? x)
    {
        {
            if (x == null)
            {
                return 0;
            }
            else
            {
                return x.Value;
            }
        }
    }

    internal static string Reason(int n, string? why)
    {
        if (Positive(n) != null)
        {
            return "ok";
        }
        else
        {
            {
                if (why == null)
                {
                    return "fails";
                }
                else
                {
                    return why;
                }
            }
        }
    }

    internal static void Varying()
    {
        int? maybe = null;
        console.Log(maybe == null ? "true" : "false");
        maybe = 3;
        console.Log(maybe != null ? "true" : "false");
    }

    static NullablesGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Nullables");
        console.Log(Describe(null));
        console.Log(Describe(41));
        string? subject4 = FirstWord("hi");
        console.Log(subject4 == null ? "nothing" : subject4);
        string? subject2 = FirstWord("");
        console.Log(subject2 == null ? "nothing" : subject2);
        console.Log((Same(null, null) ? "true" : "false") + " " + (Same("a", null) ? "true" : "false") + " " + (Same(null, "a") ? "true" : "false") + " " + (Same("a", "a") ? "true" : "false"));
        console.Log((SameInt(1, 2) ? "true" : "false") + " " + (SameInt(3, 3) ? "true" : "false") + " " + (SameInt(null, 3) ? "true" : "false"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Parse("12")} {Parse("x")}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Halved("12", 2)} {Halved("x", 2)}"));
        console.Log(Checked(7).ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{OrZero(null)} {OrZero(5)}"));
        Varying();
        Node list = new Node(1, new Node(2, new Node(3, null)));
        console.Log(list.Last().ToString(CultureInfo.InvariantCulture));
        Node? tail = list.Next;
        if (tail != null)
        {
            console.Log(tail.Value.ToString(CultureInfo.InvariantCulture));
        }
        if (Positive(-1) == null)
        {
            console.Log("negative");
        }
        int fallback;
        int? subject3 = Positive(-2);
        fallback = subject3 == null ? 0 : subject3.Value;
        console.Log(fallback.ToString(CultureInfo.InvariantCulture));
        console.Log(Reason(1, null) + " " + Reason(-1, null) + " " + Reason(-1, "bad"));
    }
}

using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace TrailingQuest;

public static class TrailingQuestGlobal
{
    internal static int? Parse(string s)
    {
        return Core.ToInt(s);
    }

    internal static int? Sum(string a, string b)
    {
        int t1;
        int? subject1 = Parse(a);
        if (subject1 == null)
        {
            return null;
        }
        else
        {
            t1 = subject1.Value;
        }
        int t2;
        int? subject21 = Parse(b);
        if (subject21 == null)
        {
            return null;
        }
        else
        {
            t2 = subject21.Value;
        }
        return t1 + t2;
    }

    internal static string? InnerLabel(Box? box)
    {
        string t3;
        string? subject5;
        Box? subject2 = box == null ? null : box.Inner;
        subject5 = subject2 == null ? null : subject2.Label;
        if (subject5 == null)
        {
            return null;
        }
        else
        {
            t3 = subject5;
        }
        return "[" + t3 + "]";
    }

    internal static IReadOnlyList<int>? FirstDigits(IReadOnlyList<string> texts)
    {
        IList<int> @out = new List<int>();
        {
            int length = texts.Count;
            int i = 0;
            while (i < length)
            {
                string text = Listed.Get(texts, i);
                i = i + 1;
                int t4;
                int? subject6 = Parse(text);
                if (subject6 == null)
                {
                    return null;
                }
                else
                {
                    t4 = subject6.Value;
                }
                @out.Add(t4);
            }
        }
        return Listed.ToReadOnlyList(@out);
    }

    internal static string Applied(string s, Func<int?, int?> f)
    {
        int? subject7 = f(Parse(s));
        return (subject7 == null ? -1 : subject7.Value).ToString(CultureInfo.InvariantCulture);
    }

    internal static string Show(int? x)
    {
        return (x == null ? -1 : x.Value).ToString(CultureInfo.InvariantCulture);
    }

    internal static int? Double(int? x)
    {
        int t5;
        if (x == null)
        {
            return null;
        }
        else
        {
            t5 = x.Value;
        }
        return t5 * 2;
    }

    static TrailingQuestGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("TrailingQuest");
        console.Log("sum: " + Show(Sum("1", "2")) + " " + Show(Sum("1", "x")) + " " + Show(Sum("y", "2")));
        Box box = new Box("outer", new Box("in", null));
        string? subject9 = InnerLabel(box);
        string? subject22 = InnerLabel(box.Inner);
        string? subject3 = InnerLabel(null);
        console.Log("inner: " + (subject9 == null ? "none" : subject9) + " " + (subject22 == null ? "none" : subject22) + " " + (subject3 == null ? "none" : subject3));
        console.Log("depth: " + Show(box.Depth) + " " + Show(new Box("leaf", null).Depth));
        IReadOnlyList<int>? subject4 = FirstDigits(Listed.CreateReadOnlyList<string>("1", "2"));
        console.Log("digits: " + (subject4 == null ? Listed.CreateReadOnlyList<int>() : subject4).Count.ToString(CultureInfo.InvariantCulture) + " " + (FirstDigits(Listed.CreateReadOnlyList<string>("1", "z")) == null ? "true" : "false"));
        console.Log("literal: " + Applied("4", Double) + " " + Applied("w", Double));
    }
}

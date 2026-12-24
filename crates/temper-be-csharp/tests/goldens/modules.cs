using Modules.Core;
using Modules.Helpers;
using Modules.Helpers.Deep;
using Modules.Machine;
using Modules.State;
using System;
using System.Globalization;
using TemperLang.Core;
using Rule = System.Func<int, int>;

namespace Modules;

public static class ModulesGlobal
{
    internal static readonly int @base;

    public static int Sum(int n)
    {
        return HelpersGlobal.Twice(n) + HelpersGlobal.Base + @base;
    }

    public static int Ruled(int n)
    {
        Rule rule = (int x) => x + 3;
        return HelpersGlobal.Applied(rule, n);
    }

    public static string Joined(int k)
    {
        Func<string, int, string, string> join = (string a, int n, string b) => a + (n + k).ToString(CultureInfo.InvariantCulture) + b;
        return join("(", 0, ")") + " " + HelpersGlobal.Combined(join, k);
    }

    static ModulesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Modules");
        int calls = HelpersGlobal.Calls;
        @base = 1;
        console.Log(DeepGlobal.Greet("modules"));
        console.Log("sum " + Sum(3).ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"share {CoreGlobal.Share(7, 2)} {HelpersGlobal.IntDoubled(21)}"));
        console.Log(new Engine("own").Name + ", " + MachineGlobal.Describe());
        HelpersGlobal.Bump();
        HelpersGlobal.Bump();
        console.Log("calls " + calls.ToString(CultureInfo.InvariantCulture));
        console.Log("calls now " + HelpersGlobal.Bump().ToString(CultureInfo.InvariantCulture));
        console.Log("ruled " + Ruled(4).ToString(CultureInfo.InvariantCulture));
        Ratio half = new Ratio(1, 2);
        string @string = (half.Eq(new Ratio(2, 4)) ? "true" : "false") + " ";
        Ratio? left = CoreGlobal.RatioOf(3, 6);
        Ratio left2 = half;
        Ratio? right = CoreGlobal.RatioOf(1, 0);
        console.Log(@string + ((left == null ? false : left.Eq(half)) ? "true" : "false") + " " + (!(right == null ? false : left2.Eq(right)) ? "true" : "false"));
        Spot moved;
        Spot spread = new Spot(1, 2);
        moved = new Spot(spread.X, 5);
        Tag tag;
        Tag spread2 = new Tag("t");
        tag = new Tag(spread2.Name, 3);
        Both<string?> both;
        Both<string?> spread3 = new Both<string?>(null, "b");
        both = new Both<string?>(spread3.First, "c");
        string? subject = tag.Name;
        string? subject2 = both.First;
        string? subject3 = both.Second;
        string names = (subject == null ? "-" : subject) + " " + (subject2 == null ? "-" : subject2) + " " + (subject3 == null ? "-" : subject3);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"spot {moved.X} {moved.Y} {names} {tag.With(1)}"));
        console.Log("joined " + Joined(2));
    }
}

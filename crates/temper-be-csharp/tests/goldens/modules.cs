using Modules.Core;
using Modules.Helpers;
using Modules.Helpers.Deep;
using Modules.Machine;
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

    public static string ViaApplies(IApplies a)
    {
        return a.Apply((string x) => x + "1");
    }

    public static string ViaSteps(ISteps a)
    {
        return a.Apply((string x) => x + "2");
    }

    public static string ViaOn<T>(IOn<T> a, T f)
    {
        return a.Apply(f);
    }

    public static string ViaAgain(IAgain a)
    {
        return a.Apply((string x) => x + "3");
    }

    public static string ViaPlainly(IPlainly a)
    {
        return ((IOn<Func<string, string>>)a).Apply((string x) => x + "4");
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
        string value = (half.Eq(new Ratio(2, 4)) ? "true" : "false") + " ";
        Ratio? left = CoreGlobal.RatioOf(3, 6);
        string @string = value + ((left == null ? false : left.Eq(half)) ? "true" : "false") + " ";
        Ratio left2 = half;
        Ratio? right = CoreGlobal.RatioOf(1, 0);
        console.Log(@string + (!(right == null ? false : left2.Eq(right)) ? "true" : "false"));
        Func<string, string> tripled = (string x) => x + "t";
        Both paired = new Both("a");
        string added = paired.Apply((string x) => x + "5");
        console.Log("paired " + ViaSteps(paired) + " " + ViaOn(paired, tripled) + " " + paired.Apply(tripled) + " " + added);
    }
}

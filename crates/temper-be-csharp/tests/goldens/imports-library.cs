using Modules;
using Modules.Core;
using Modules.Helpers;
using Modules.State;
using Renamed;
using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using Rule = System.Func<int, int>;

namespace ImportsLibrary;

public static class ImportsLibraryGlobal
{
    public static int Both(int n)
    {
        return ModulesGlobal.Sum(n) + HelpersGlobal.Twice(n) + HelpersGlobal.Base;
    }

    /// <param name="rule"><c>int Rule(int x)</c></param>
    public static int ViaRule(Rule rule)
    {
        return HelpersGlobal.Applied(rule, 1);
    }

    public static string Wrapped(int k)
    {
        Func<string, int, string, string> wrap = (string a, int n, string b) => a + n.ToString(CultureInfo.InvariantCulture) + b;
        return HelpersGlobal.Combined(wrap, k);
    }

    static ImportsLibraryGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("ImportsLibrary");
        console.Log("both " + Both(2).ToString(CultureInfo.InvariantCulture));
        Ratio third = new Ratio(1, 3);
        string @string = "ratio " + (third.Eq(new Ratio(3, 9)) ? "true" : "false") + " ";
        Ratio? left = CoreGlobal.RatioOf(2, 6);
        Ratio? left2 = CoreGlobal.RatioOf(1, 0);
        console.Log(@string + ((left == null ? false : left.Eq(third)) ? "true" : "false") + " " + ((left2 == null ? false : left2.Eq(third)) ? "true" : "false"));
        int ruledBy = ViaRule((int x) => x * 5);
        console.Log("viaRule " + ruledBy.ToString(CultureInfo.InvariantCulture));
        Rule added = HelpersGlobal.RuleOf(2);
        IReadOnlyList<Rule> rules = Listed.CreateReadOnlyList<Rule>(added, HelpersGlobal.RuleOf(3));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"ruleOf {added(1)} {HelpersGlobal.Applied(Listed.Get(rules, 1), 1)}"));
        console.Log("wrapped " + Wrapped(1));
        Checked @checked = new Checked(RenamedGlobal.Lambda(RenamedGlobal.Native));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"renamed {@checked.Delete()} {@checked.Local} {@checked.End}"));
        Builtins b = new Builtins(4);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"builtins {b.Hash} {b.Get(1)} {b.Set(3)} {b.Map(5)} {b.Format()} {b.Int} {b.Later()}"));
        console.Log(b.Print());
        Spot far;
        Spot spread = new Spot(3, 4);
        far = new Spot(9, spread.Y);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"spot far {far.X} {far.Y}"));
    }
}

using Modules;
using Modules.Core;
using Modules.Helpers;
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

    static ImportsLibraryGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("ImportsLibrary");
        console.Log("both " + Both(2).ToString(CultureInfo.InvariantCulture));
        Ratio third = new Ratio(1, 3);
        string value = "ratio " + (third.Eq(new Ratio(3, 9)) ? "true" : "false") + " ";
        Ratio? left = CoreGlobal.RatioOf(2, 6);
        string @string = value + ((left == null ? false : left.Eq(third)) ? "true" : "false") + " ";
        Ratio? left2 = CoreGlobal.RatioOf(1, 0);
        console.Log(@string + ((left2 == null ? false : left2.Eq(third)) ? "true" : "false"));
        int ruledBy = ViaRule((int x) => x * 5);
        console.Log("viaRule " + ruledBy.ToString(CultureInfo.InvariantCulture));
        Rule added = HelpersGlobal.RuleOf(2);
        IReadOnlyList<Rule> rules = Listed.CreateReadOnlyList<Rule>(added, HelpersGlobal.RuleOf(3));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"ruleOf {added(1)} {HelpersGlobal.Applied(Listed.Get(rules, 1), 1)}"));
        Func<string, string> doubled = (string x) => x + "d";
        Joined joined = new Joined("b");
        string fived = joined.Apply((string x) => x + "5");
        console.Log("joined " + ModulesGlobal.ViaApplies(joined) + " " + ModulesGlobal.ViaOn(joined, doubled) + " " + joined.Apply(doubled) + " " + fived);
        Chained chained = new Chained("c");
        console.Log("chained " + ModulesGlobal.ViaAgain(chained) + " " + ModulesGlobal.ViaApplies(chained) + " " + ModulesGlobal.ViaOn(chained, doubled) + " " + chained.Apply(doubled));
        Plain plain = new Plain("p");
        console.Log("plainly " + ModulesGlobal.ViaPlainly(plain) + " " + ModulesGlobal.ViaOn(plain, doubled) + " " + plain.Apply(doubled));
        OnlySteps onlySteps = new OnlySteps("o");
        console.Log("steps " + ModulesGlobal.ViaSteps(onlySteps) + " " + onlySteps.Apply(doubled));
        Checked @checked = new Checked(RenamedGlobal.Lambda(RenamedGlobal.Native));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"renamed {@checked.Delete()} {@checked.Local} {@checked.End}"));
        Builtins b = new Builtins(4);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"builtins {b.Hash} {b.Get(1)} {b.Set(3)} {b.Map(5)} {b.Format()} {b.Int} {b.Later()}"));
        console.Log(b.Print());
    }
}

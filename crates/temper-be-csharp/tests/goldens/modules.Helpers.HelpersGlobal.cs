using Modules.Helpers.Deep;
using System;
using TemperLang.Core;
using Combine = System.Func<string, int, string, string>;
using Rule = System.Func<int, int>;

namespace Modules.Helpers;

public static class HelpersGlobal
{
    public static readonly int Base;
    public static volatile int Calls;
    private static readonly object moduleLock = new();

    public static int Twice(int x)
    {
        return x * 2;
    }

    public static int IntDoubled(int x)
    {
        return Twice(x);
    }

    /// <param name="rule"><c>int Rule(int x)</c></param>
    public static int Applied(Rule rule, int x)
    {
        return rule(x);
    }

    /// <returns><c>int Rule(int x)</c></returns>
    public static Rule RuleOf(int k)
    {
        return (int x) => x + k;
    }

    public static int Bump()
    {
        lock (moduleLock)
        {
            Calls = Calls + 1;
        }
        return Calls;
    }

    /// <param name="combine"><c>string Combine(string a, int k, string b)</c></param>
    public static string Combined(Combine combine, int k)
    {
        Func<string, int, string, string> pad = (string a, int n, string b) => combine(a, n * 10, b);
        return pad("<", k, ">");
    }

    static HelpersGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Modules.Helpers");
        Base = 10;
        Calls = 0;
        console.Log(DeepGlobal.Greet("helpers"));
    }
}

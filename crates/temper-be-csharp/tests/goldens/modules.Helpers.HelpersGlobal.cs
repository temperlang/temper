using Modules.Helpers.Deep;
using TemperLang.Core;
using Rule = System.Func<int, int>;
using Then = System.Action;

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

    /// <param name="then"><c>void Then()</c></param>
    public static string KeptText(string s, Then then)
    {
        then();
        return s;
    }

    public static int Bump()
    {
        lock (moduleLock)
        {
            Calls = Calls + 1;
        }
        return Calls;
    }

    static HelpersGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Modules.Helpers");
        Base = 10;
        Calls = 0;
        console.Log(DeepGlobal.Greet("helpers"));
    }
}

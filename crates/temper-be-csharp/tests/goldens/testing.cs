using System.Globalization;
using TemperLang.Core;

namespace Testing;

using Step = System.Func<int, int>;

public static class TestingGlobal
{
    public static int Twice(int n)
    {
        return n * 2;
    }

    /// <param name="f"><c>int Step(int n)</c></param>
    internal static int Stepped(Step f, int n)
    {
        return f(n);
    }

    static TestingGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Testing");
        console.Log("init " + Stepped(Twice, 1).ToString(CultureInfo.InvariantCulture));
    }
}

using System.Globalization;
using TemperLang.Core;

namespace Errors;

public static class ErrorsGlobal
{
    public static int Good(int x)
    {
        return x + 1;
    }

    internal static int Mismatched(int x)
    {
        throw Core.Panic("panic");
    }

    internal static int Undeclared()
    {
        throw Core.Panic("panic");
    }

    internal static int UnknownType(object x)
    {
        return 1;
    }

    internal static int AfterUnclosed(int x)
    {
        return x * 3;
    }

    static ErrorsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Errors");
        Box box = new Box(3);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Good(1)} {UnknownType(1)} {AfterUnclosed(2)} {box.Get()}"));
        console.Log(Mismatched(1).ToString(CultureInfo.InvariantCulture));
        console.Log(Undeclared().ToString(CultureInfo.InvariantCulture));
    }
}

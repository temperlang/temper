using System;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsDivisionByZeroPassesEveryHandler;

public static class HostExceptionsDivisionByZeroPassesEveryHandlerGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsDivisionByZeroPassesEveryHandlerConnected.HostFails(n);
    }

    public static int Specific(Func<int> f)
    {
        try
        {
            return f();
        }
        catch (Oops)
        {
            return -1;
        }
    }

    public static Task<int> HostBroken()
    {
        return HostExceptionsDivisionByZeroPassesEveryHandlerConnected.HostBroken();
    }

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    internal static int Divided(int n)
    {
        if (n < 0)
        {
            throw new Oops();
        }
        return Core.Div(10, n);
    }

    static HostExceptionsDivisionByZeroPassesEveryHandlerGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsDivisionByZeroPassesEveryHandler");
        console.Log("before");
        int d;
        try
        {
            d = Divided(0);
        }
        catch (Oops)
        {
            d = -1;
        }
        console.Log("after " + d.ToString(CultureInfo.InvariantCulture));
    }
}

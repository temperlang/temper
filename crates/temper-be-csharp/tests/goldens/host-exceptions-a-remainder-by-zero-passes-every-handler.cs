using System;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsARemainderByZeroPassesEveryHandler;

public static class HostExceptionsARemainderByZeroPassesEveryHandlerGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsARemainderByZeroPassesEveryHandlerConnected.HostFails(n);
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
        return HostExceptionsARemainderByZeroPassesEveryHandlerConnected.HostBroken();
    }

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    internal static int Remainder(int n)
    {
        if (n < 0)
        {
            throw new Oops();
        }
        return Core.Mod(10, n);
    }

    static HostExceptionsARemainderByZeroPassesEveryHandlerGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsARemainderByZeroPassesEveryHandler");
        console.Log("before");
        int m;
        try
        {
            m = Remainder(0);
        }
        catch (Oops e)
        {
            console.Log("caught " + e.Message);
            m = -1;
        }
        console.Log("after " + m.ToString(CultureInfo.InvariantCulture));
    }
}

using System;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsSpecificHandler;

public static class HostExceptionsSpecificHandlerGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsSpecificHandlerConnected.HostFails(n);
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
        return HostExceptionsSpecificHandlerConnected.HostBroken();
    }

    static HostExceptionsSpecificHandlerGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsSpecificHandler");
        console.Log("before");
        int h = Specific(() => HostFails(1));
        console.Log("after " + h.ToString(CultureInfo.InvariantCulture));
    }
}

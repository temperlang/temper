using CountErrors;
using System;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsSeveralLibrariesHandler;

public static class HostExceptionsSeveralLibrariesHandlerGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsSeveralLibrariesHandlerConnected.HostFails(n);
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
        return HostExceptionsSeveralLibrariesHandlerConnected.HostBroken();
    }

    static HostExceptionsSeveralLibrariesHandlerGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsSeveralLibrariesHandler");
        console.Log("before");
        int j;
        try
        {
            j = CountErrorsGlobal.ParseCount("two") + HostFails(1);
        }
        catch (Exception e) when (e is CountException || e is OopsException)
        {
            console.Log("caught " + e.Message);
            j = -1;
        }
        console.Log("after " + j.ToString(CultureInfo.InvariantCulture));
    }
}

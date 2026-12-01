using CountErrors;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibraries;

public static class HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesConnected.HostFails(n);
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
        return HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesConnected.HostBroken();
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

    static HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibraries");
        console.Log("before");
        IReadOnlyList<int> d;
        try
        {
            d = Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<string>("zero"), (string t) => Divided(CountErrorsGlobal.ParseCount(t))));
        }
        catch (Exception failure1) when (failure1 is OopsException || failure1 is CountException)
        {
            d = Listed.CreateReadOnlyList<int>(-1);
        }
        console.Log("after " + Listed.Get(d, 0).ToString(CultureInfo.InvariantCulture));
    }
}

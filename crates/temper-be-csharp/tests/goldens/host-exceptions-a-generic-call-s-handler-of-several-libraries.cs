using CountErrors;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAGenericCallSHandlerOfSeveralLibraries;

public static class HostExceptionsAGenericCallSHandlerOfSeveralLibrariesGlobal
{
    internal static readonly ILoggingConsole console;

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAGenericCallSHandlerOfSeveralLibrariesConnected.HostFails(n);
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
        return HostExceptionsAGenericCallSHandlerOfSeveralLibrariesConnected.HostBroken();
    }

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    internal static int Checked(int n)
    {
        if (n > 1)
        {
            throw new Oops();
        }
        return n;
    }

    internal static string Counted(IReadOnlyList<string> texts)
    {
        IReadOnlyList<int> counts;
        try
        {
            counts = Listed.ToReadOnlyList(Enumerable.Select(texts, (string t) => Checked(CountErrorsGlobal.ParseCount(t))));
        }
        catch (Exception e) when (e is OopsException || e is CountException)
        {
            console.Log("caught " + e.Message);
            counts = Listed.CreateReadOnlyList<int>();
        }
        return "[" + Listed.Join(counts, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + "]";
    }

    static HostExceptionsAGenericCallSHandlerOfSeveralLibrariesGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAGenericCallSHandlerOfSeveralLibraries");
        console.Log("before");
        console.Log("counted " + Counted(Listed.CreateReadOnlyList<string>("zero", "zero")));
        console.Log("counted " + Counted(Listed.CreateReadOnlyList<string>("zero", "nine")));
        console.Log("counted " + Counted(Listed.CreateReadOnlyList<string>("two")));
        IReadOnlyList<int> h;
        try
        {
            h = Listed.ToReadOnlyList(Enumerable.Select(Listed.CreateReadOnlyList<string>("zero"), (string t) => CountErrorsGlobal.ParseCount(t) + HostFails(1)));
        }
        catch (Exception failure1) when (failure1 is OopsException || failure1 is CountException)
        {
            h = Listed.CreateReadOnlyList<int>(-1);
        }
        console.Log("after " + Listed.Get(h, 0).ToString(CultureInfo.InvariantCulture));
    }
}

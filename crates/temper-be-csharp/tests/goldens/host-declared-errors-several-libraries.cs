using CountErrors;
using System;
using System.Globalization;
using TemperLang.Core;

namespace HostDeclaredErrorsSeveralLibraries;

public static class HostDeclaredErrorsSeveralLibrariesGlobal
{
    internal static readonly ILoggingConsole console;

    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    public static int HostLookup(string key)
    {
        return HostDeclaredErrorsSeveralLibrariesConnected.HostLookup(key);
    }

    internal static int Total(string key, string count)
    {
        try
        {
            return HostLookup(key) + CountErrorsGlobal.ParseCount(count);
        }
        catch (Exception e) when (e is HostDeclaredErrorsException || e is CountException)
        {
            console.Log("caught " + e.Message);
            return e is NotFound ? -1 : -2;
        }
    }

    /// <exception cref="Unreadable">Where it fails with Unreadable.</exception>
    internal static int Reading(string key, string count)
    {
        try
        {
            return HostLookup(key) + CountErrorsGlobal.ParseCount(count);
        }
        catch (Exception failure) when (failure is HostDeclaredErrorsException || failure is CountException)
        {
            throw new Unreadable(key, failure);
        }
    }

    /// <exception cref="Zero">Where it fails with Zero.</exception>
    internal static int Nonzero(int n)
    {
        if (n == 0)
        {
            throw new Zero();
        }
        else
        {
            return n;
        }
    }

    internal static int Ratio(string key, string count)
    {
        try
        {
            return Core.Div(HostLookup(key), Nonzero(CountErrorsGlobal.ParseCount(count)));
        }
        catch (Exception failure1) when (failure1 is HostDeclaredErrorsException || failure1 is Problem || failure1 is CountException)
        {
            return -9;
        }
    }

    static HostDeclaredErrorsSeveralLibrariesGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostDeclaredErrorsSeveralLibraries");
        console.Log("before");
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Total("a", "two")} {Total("z", "two")} {Total("a", "x")}"));
        int r;
        try
        {
            r = Reading("a", "x");
        }
        catch (Unreadable e)
        {
            string @string = e.Message + ", caused by ";
            string? subject;
            Exception? subject2 = e.InnerException;
            subject = subject2 == null ? null : subject2.Message;
            console.Log(@string + (subject == null ? "nothing" : subject));
            r = 0;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{r} {Ratio("a", "two")} {Ratio("a", "zero")} {Ratio("a", "x")} {Ratio("z", "two")}"));
        CountErrorsGlobal.ParseCount("x");
        console.Log("after");
    }
}

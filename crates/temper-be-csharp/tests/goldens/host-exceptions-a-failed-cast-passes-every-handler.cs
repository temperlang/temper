using CountErrors;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAFailedCastPassesEveryHandler;

public static class HostExceptionsAFailedCastPassesEveryHandlerGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAFailedCastPassesEveryHandlerConnected.HostFails(n);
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
        return HostExceptionsAFailedCastPassesEveryHandlerConnected.HostBroken();
    }

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    internal static int Checked(int n)
    {
        if (n < 0)
        {
            throw new Oops();
        }
        return n;
    }

    static HostExceptionsAFailedCastPassesEveryHandlerGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAFailedCastPassesEveryHandler");
        console.Log("before");
        IReadOnlyList<IShape> shapes = Listed.CreateReadOnlyList<IShape>(new Square(2), new Circle());
        int total;
        try
        {
            int side = Core.Cast<Square>(Listed.Get(shapes, 1)).Side;
            total = CountErrorsGlobal.ParseCount("two") + Checked(side);
        }
        catch (Exception e) when (e is CountException || e is OopsException)
        {
            console.Log("caught " + e.Message);
            total = -1;
        }
        console.Log("after " + total.ToString(CultureInfo.InvariantCulture));
    }
}

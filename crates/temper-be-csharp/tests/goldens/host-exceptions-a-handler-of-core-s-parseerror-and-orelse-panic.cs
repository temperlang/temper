using System;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanic;

public static class HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected.HostFails(n);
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
        return HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected.HostBroken();
    }

    /// <exception cref="ParseError">Where it fails with ParseError.</exception>
    internal static int Parsed(string text)
    {
        int n = Core.ToInt(text);
        int t1;
        try
        {
            t1 = HostFails(1);
        }
        catch (Oops failure1)
        {
            throw Core.Panic("panic", failure1);
        }
        return n + t1;
    }

    static HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanic");
        console.Log("before");
        int v;
        try
        {
            v = Parsed("1");
        }
        catch (ParseError)
        {
            v = -1;
        }
        console.Log("after " + v.ToString(CultureInfo.InvariantCulture));
    }
}

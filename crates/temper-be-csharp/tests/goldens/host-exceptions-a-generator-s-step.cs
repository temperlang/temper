using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAGeneratorSStep;

public static class HostExceptionsAGeneratorSStepGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAGeneratorSStepConnected.HostFails(n);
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
        return HostExceptionsAGeneratorSStepConnected.HostBroken();
    }

    internal static IEnumerable<int> Generated(Func<IEnumerable<int>> make)
    {
        return make();
    }

    internal static IEnumerable<int> Steps(bool host)
    {
        IEnumerable<int> fnSteps1()
        {
            if (host)
            {
                int yielded1 = HostFails(1);
                yield return yielded1;
            }
            throw new Oops();
        }
        IGenerator<int> fn()
        {
            return Core.AdaptGenerator<int>(fnSteps1, e1 => e1 is Oops);
        }
        return Generated(fn);
    }

    internal static string Stepped(IEnumerable<int> g)
    {
        bool failed = false;
        BrokenGenerator? caught = null;
        try
        {
            Core.GeneratorNext(g);
        }
        catch (BrokenGenerator failure)
        {
            caught = failure;
            failed = true;
        }
        if (failed)
        {
            {
                BrokenGenerator e = caught!;
                string @string = e.Message + ", caused by an Oops: ";
                Exception? it = Core.Cause(e);
                return @string + (it != null && it! is Oops ? "true" : "false");
            }
        }
        return "no error";
    }

    static HostExceptionsAGeneratorSStepGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAGeneratorSStep");
        console.Log("before");
        console.Log(Stepped(Steps(false)));
        console.Log(Stepped(Steps(true)));
    }
}

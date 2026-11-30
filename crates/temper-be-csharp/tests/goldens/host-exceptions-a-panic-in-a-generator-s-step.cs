using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using TemperLang.Core;

namespace HostExceptionsAPanicInAGeneratorSStep;

public static class HostExceptionsAPanicInAGeneratorSStepGlobal
{
    /// <exception cref="Oops">Where it fails with Oops.</exception>
    public static int HostFails(int n)
    {
        return HostExceptionsAPanicInAGeneratorSStepConnected.HostFails(n);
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
        return HostExceptionsAPanicInAGeneratorSStepConnected.HostBroken();
    }

    internal static IEnumerable<int> Generated(Func<IEnumerable<int>> make)
    {
        return make();
    }

    static HostExceptionsAPanicInAGeneratorSStepGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostExceptionsAPanicInAGeneratorSStep");
        console.Log("before");
        IEnumerable<int> fnSteps1()
        {
            IReadOnlyList<int> ls = Listed.CreateReadOnlyList<int>(1);
            yield return Listed.Get(ls, 5);
            throw new Oops();
        }
        IGenerator<int> fn()
        {
            return Core.AdaptGenerator<int>(fnSteps1, e1 => e1 is Oops);
        }
        IEnumerable<int> outOfBounds = Generated(fn);
        IGeneratorResult<int>? r;
        try
        {
            r = Core.GeneratorNext(outOfBounds);
        }
        catch (BrokenGenerator e)
        {
            console.Log("caught " + e.Message);
            r = null;
        }
        console.Log("after " + (r == null ? "true" : "false"));
    }
}

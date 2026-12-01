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
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            IReadOnlyList<int>? ls = null;
            Oops? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        ls = Listed.CreateReadOnlyList<int>(1);
                        caseIndex = 4;
                    }
                    else if (caseIndexLocal == 1)
                    {
                        throw Core.WithCause(new BrokenGenerator(), caught!);
                    }
                    else if (caseIndexLocal == 2)
                    {
                        caseIndex = 3;
                        return new ValueResult<int>(-1);
                    }
                    else if (caseIndexLocal == 3)
                    {
                        try
                        {
                            throw new Oops();
                        }
                        catch (Oops failure)
                        {
                            caught = failure;
                            caseIndex = 1;
                            continue;
                        }
                    }
                    else if (caseIndexLocal == 4)
                    {
                        caseIndex = 5;
                        return new ValueResult<int>(Listed.Get(ls!, 0));
                    }
                    else if (caseIndexLocal == 5)
                    {
                        caseIndex = 6;
                        return new ValueResult<int>(Listed.Get(ls!, 5));
                    }
                    else if (caseIndexLocal == 6)
                    {
                        try
                        {
                            throw new Oops();
                        }
                        catch (Oops)
                        {
                            caseIndex = 2;
                            continue;
                        }
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        IEnumerable<int> outOfBounds = Generated(fn);
        try
        {
            Core.GeneratorNext(outOfBounds);
        }
        catch (BrokenGenerator)
        {
        }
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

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
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            Oops? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        caseIndex = 4;
                        return new ValueResult<int>(0);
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
                        try
                        {
                            if (host)
                            {
                                HostFails(1);
                            }
                        }
                        catch (Oops)
                        {
                            caseIndex = 2;
                            continue;
                        }
                        caseIndex = 3;
                    }
                    else
                    {
                        return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated(fn);
    }

    internal static string Stepped(IEnumerable<int> g)
    {
        try
        {
            Core.GeneratorNext(g);
        }
        catch (BrokenGenerator)
        {
        }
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

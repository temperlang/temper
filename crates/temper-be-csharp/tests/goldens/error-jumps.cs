using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace ErrorJumps;

public static class ErrorJumpsGlobal
{
    /// <exception cref="NotFound">Where it fails with NotFound.</exception>
    public static int Lookup(string key)
    {
        if (key == "a")
        {
            return 1;
        }
        throw new NotFound(key);
    }

    public static string Scan(IReadOnlyList<string> keys)
    {
        string @out = "";
        {
            int length = keys.Count;
            int i = 0;
            while (i < length)
            {
                string k = Listed.Get(keys, i);
                i = i + 1;
                try
                {
                    if (k == "stop")
                    {
                        break;
                    }
                    @out = @out + Lookup(k).ToString(CultureInfo.InvariantCulture);
                }
                catch (NotFound e)
                {
                    @out = @out + "!" + e.Key;
                }
            }
        }
        return @out;
    }

    /// <exception cref="TooBig">Where it fails with TooBig.</exception>
    internal static int Checked(int n)
    {
        if (n > 2)
        {
            throw new TooBig(n);
        }
        return n;
    }

    internal static IEnumerable<int> Generated(Func<IEnumerable<int>> make)
    {
        return make();
    }

    static ErrorJumpsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("ErrorJumps");
        console.Log(Scan(Listed.CreateReadOnlyList<string>("a", "x", "stop", "a")));
        IEnumerable<int> fnSteps1()
        {
            {
                int i = 1;
                while (i < 5)
                {
                    {
                        TooBig e;
                        int yielded1;
                        yield return i * 10;
                        try
                        {
                            yielded1 = Checked(i);
                        }
                        catch (TooBig failure1)
                        {
                            e = failure1;
                            goto CATCH1;
                        }
                        yield return yielded1;
                        goto OK1;
                        CATCH1: ;
                        {
                            yield return -e.N;
                        }
                        OK1: ;
                    }
                    i = i + 1;
                }
            }
        }
        IGenerator<int> fn()
        {
            return Core.AdaptGenerator<int>(fnSteps1);
        }
        IEnumerable<int> caught = Generated(fn);
        IList<string> taken = new List<string>();
        while (true)
        {
            IGeneratorResult<int> r;
            bool failed = false;
            IGeneratorResult<int>? held = null;
            try
            {
                held = Core.GeneratorNext(caught);
            }
            catch (BrokenGenerator)
            {
                failed = true;
            }
            if (failed)
            {
                break;
            }
            else
            {
                r = held!;
            }
            if (r is ValueResult<int>)
            {
                taken.Add(((ValueResult<int>)r).Value.ToString(CultureInfo.InvariantCulture));
            }
            else
            {
                break;
            }
        }
        console.Log(Listed.Join(taken, " ", (string s) => s));
    }
}

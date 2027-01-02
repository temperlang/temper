using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncJumps;

internal class Meter
{
    private readonly string name;
    private int total;

    public Meter(string name)
    {
        this.name = name;
        this.total = 0;
    }

    public int Total
    {
        get
        {
            return this.total;
        }
        set
        {
            this.total = value;
        }
    }

    public void Add(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps7()
        {
            int got;
            {
                Task<int> promise7;
                try
                {
                    promise7 = AsyncJumpsGlobal.Soon(n);
                }
                catch
                {
                    goto CATCH7;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise7);
                try
                {
                    got = promise7.Result;
                }
                catch
                {
                    goto CATCH7;
                }
                goto OK7;
                CATCH7: ;
                {
                    got = 0;
                }
                OK7: ;
            }
            this.total = this.total + got;
            AsyncJumpsGlobal.console.Log(this.name + " " + this.total.ToString(CultureInfo.InvariantCulture));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps7);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}

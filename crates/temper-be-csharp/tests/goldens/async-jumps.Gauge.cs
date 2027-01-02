using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;

namespace AsyncJumps;

internal class Gauge
{
    private int level;

    public Gauge(int level)
    {
        this.level = level;
    }

    public int Level
    {
        get
        {
            return this.level;
        }
        set
        {
            this.level = value;
        }
    }

    public void Fill(int n)
    {
        IEnumerable<Tuple<object?>> fnSteps8()
        {
            int t2;
            {
                Task<int> promise8;
                try
                {
                    promise8 = AsyncJumpsGlobal.Soon(n);
                }
                catch
                {
                    goto CATCH8;
                }
                yield return global::TemperLang.Core.Async.AwakeUpon(promise8);
                try
                {
                    t2 = promise8.Result;
                }
                catch
                {
                    goto CATCH8;
                }
                goto OK8;
                CATCH8: ;
                {
                    t2 = -1;
                }
                OK8: ;
            }
            this.level = t2;
            AsyncJumpsGlobal.console.Log("gauge " + this.level.ToString(CultureInfo.InvariantCulture));
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps8);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}

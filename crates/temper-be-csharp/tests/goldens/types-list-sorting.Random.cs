using System;
using TemperLang.Core;

namespace Sorting;

internal class Random
{
    private long seed;

    public Random(long seed)
    {
        this.seed = seed;
    }

    public int Next(int limit)
    {
        this.seed = Core.ModSafe(this.seed * 16807L, 2147483647L);
        long value;
        try
        {
            value = Core.Mod(this.seed, (long)limit);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        return (int)value;
    }

    public long State
    {
        get
        {
            return this.seed;
        }
    }
}

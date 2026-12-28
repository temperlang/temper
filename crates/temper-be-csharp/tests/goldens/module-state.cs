using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace ModuleState;

public static class ModuleStateGlobal
{
    public static readonly string Greeting;
    internal static volatile int count;
    internal static readonly int limit;
    public static volatile int Total;
    public static volatile int Ticks;
    internal static readonly IReadOnlyList<string> prefixes;
    internal static readonly Palette paletteWarm;
    public static readonly Palette Favorite;
    internal static volatile int steps;
    private static readonly object moduleLock = new();

    internal static int Bump()
    {
        lock (moduleLock)
        {
            count = count + 1;
        }
        Total = Total + count;
        return count;
    }

    public static void WriteTicks(int n)
    {
        Ticks = n;
    }

    public static void Tick()
    {
        lock (moduleLock)
        {
            Ticks = Ticks + 1;
        }
    }

    internal static int StepTwice()
    {
        lock (moduleLock)
        {
            steps = steps + 1;
        }
        int stepped = Step();
        return stepped + steps;
    }

    internal static int Step()
    {
        lock (moduleLock)
        {
            steps = steps + 1;
        }
        return steps;
    }

    public static string Report()
    {
        return string.Create(CultureInfo.InvariantCulture, $"{Greeting} {Bump()} of {limit} {Total}");
    }

    static ModuleStateGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("ModuleState");
        Greeting = "hi";
        count = 0;
        limit = 3;
        Total = 10;
        Ticks = 0;
        int local = 1;
        prefixes = Listed.CreateReadOnlyList<string>("p-");
        paletteWarm = Palette.Named("warm");
        Favorite = paletteWarm;
        steps = 0;
        local = local + limit;
        console.Log(Report());
        console.Log(Report());
        console.Log("local " + local.ToString(CultureInfo.InvariantCulture));
        console.Log(paletteWarm.Name + " " + Favorite.Name);
        console.Log("then " + StepTwice().ToString(CultureInfo.InvariantCulture));
    }
}

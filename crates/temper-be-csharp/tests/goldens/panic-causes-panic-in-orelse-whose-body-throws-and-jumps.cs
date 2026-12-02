using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace PanicCausesPanicInOrelseWhoseBodyThrowsAndJumps;

public static class PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsGlobal
{
    internal static readonly ILoggingConsole console;

    internal static int Noisy(int n)
    {
        console.Log("made " + n.ToString(CultureInfo.InvariantCulture));
        return n;
    }

    internal static int First(IReadOnlyList<int> ns)
    {
        int found = 0;
        {
            int i = 0;
            while (i < ns.Count)
            {
                int n = Listed.Get(ns, i);
                try
                {
                    if (n <= 0)
                    {
                        throw new NotPositive(Noisy(n));
                    }
                    if (found > 0)
                    {
                        break;
                    }
                    found = n;
                }
                catch (NotPositive failure1)
                {
                    throw Core.Panic("panic", failure1);
                }
                i = i + 1;
            }
        }
        return found;
    }

    static PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("PanicCausesPanicInOrelseWhoseBodyThrowsAndJumps");
        console.Log("before");
        console.Log("after " + First(Listed.CreateReadOnlyList<int>(1, -2)).ToString(CultureInfo.InvariantCulture));
    }
}

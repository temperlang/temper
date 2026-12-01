using System.Globalization;
using TemperLang.Core;

namespace Jumps;

public static class JumpsGlobal
{
    internal static int Search(int n)
    {
        int found = -1;
        int i = 0;
        while (i < n)
        {
            int j = 0;
            while (true)
            {
                if (j >= n)
                {
                    break;
                }
                if (i * j == 6)
                {
                    found = i * 10 + j;
                    goto outerEnd;
                }
                j = j + 1;
            }
            i = i + 1;
        }
        outerEnd: ;
        return found;
    }

    internal static int Odds(int n)
    {
        int k = 0;
        int sum = 0;
        do
        {
            k = k + 1;
            if ((k & 1) == 0)
            {
                continue;
            }
            sum = sum + k;
        } while (k < n);
        return sum;
    }

    internal static int Tally()
    {
        int total = 0;
        int i = 0;
        while (true)
        {
            i = i + 1;
            switch (i)
            {
                case 1:
                case 2:
                    continue;
                case 6:
                    goto scanEnd;
                default:
                    {
                        int step = i + 100;
                        total = total + step;
                        break;
                    }
            }
        }
        scanEnd: ;
        return total;
    }

    static JumpsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Jumps");
        console.Log(Search(5).ToString(CultureInfo.InvariantCulture));
        console.Log(Odds(9).ToString(CultureInfo.InvariantCulture));
        console.Log(Tally().ToString(CultureInfo.InvariantCulture));
    }
}

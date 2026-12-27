using System.Globalization;
using TemperLang.Core;

namespace Jumps;

public static class JumpsGlobal
{
    internal static readonly ILoggingConsole console;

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

    internal static int Pick(int n)
    {
        int r = 0;
        if (n == 1)
        {
            int c = 3;
            console.Log(c.ToString(CultureInfo.InvariantCulture));
            r = c;
        }
        else if (n == 2)
        {
            int c = 4;
            console.Log(c.ToString(CultureInfo.InvariantCulture));
            r = c;
        }
        return r;
    }

    static JumpsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Jumps");
        console.Log(Search(5).ToString(CultureInfo.InvariantCulture));
        console.Log(Odds(9).ToString(CultureInfo.InvariantCulture));
        int sum = Pick(1) + Pick(2) + Pick(3);
        console.Log(sum.ToString(CultureInfo.InvariantCulture));
    }
}

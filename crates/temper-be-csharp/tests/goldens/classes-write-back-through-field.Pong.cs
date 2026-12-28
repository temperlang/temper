using System.Globalization;

namespace WriteBackThroughField;

internal class Pong
{
    public Pong()
    {
    }

    public void Pong_(Ping a)
    {
        {
            a.N = a.N + 1;
        }
    }

    public int Bump(Ping a, int by)
    {
        {
            a.N = a.N + by;
        }
        return a.N;
    }

    public string Values(Ping a)
    {
        int t2 = a.N + 1;
        a.N = t2;
        int doubled = t2 * 2;
        int before;
        int t = a.N;
        a.N = t + 1;
        before = t;
        int after;
        int t3 = a.N + 1;
        a.N = t3;
        after = t3;
        return string.Create(CultureInfo.InvariantCulture, $"{doubled} {before} {after}");
    }
}

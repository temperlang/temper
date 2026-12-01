namespace CoreNamed.Core;

public static class CoreGlobal
{
    public static string Greet(string who)
    {
        return "hello from " + who;
    }

    public static int Share(int n, int d)
    {
        if (d == 0)
        {
            return 0;
        }
        else
        {
            return global::TemperLang.Core.Core.Div(n, d);
        }
    }
}

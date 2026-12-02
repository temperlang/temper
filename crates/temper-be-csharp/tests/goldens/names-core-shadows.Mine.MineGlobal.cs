namespace CoreShadows.Mine;

public static class MineGlobal
{
    internal static readonly int Boolean;

    public static int Ignore(int x)
    {
        return x + 1;
    }

    public static int Summary()
    {
        String s = new String(3);
        List l = new List(4);
        int calls = 0;
        int counted()
        {
            calls = calls + 1;
            return calls;
        }
        counted();
        Ignore(counted());
        return s.Text + s.Doubled + l.N + Ignore(10) + Boolean + calls;
    }

    static MineGlobal()
    {
        Boolean = 7;
    }
}

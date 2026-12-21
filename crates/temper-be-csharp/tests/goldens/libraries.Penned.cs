using PenMaker = System.Func<string, Libraries.Penned>;

namespace Libraries;

public class Penned
{
    private readonly string text;

    internal Penned(string text)
    {
        this.text = text;
    }

    public string Text
    {
        get
        {
            return this.text;
        }
    }

    public static PenMaker Maker
    {
        get
        {
            return LibrariesGlobal.pennedMaker;
        }
    }
}

namespace Libraries;

public class Loud
{
    private readonly string text;

    internal Loud(string text)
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

    public static Loud Shouted(string text)
    {
        return new Shout(text).Raised();
    }
}

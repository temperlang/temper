namespace Libraries;

internal class Shout
{
    private readonly string text;

    public Shout(string text)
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

    public Loud Raised()
    {
        return new Loud(this.text + "!");
    }
}

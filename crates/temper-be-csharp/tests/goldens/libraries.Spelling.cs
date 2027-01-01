namespace Libraries;

internal class Spelling
{
    private readonly string text;

    public Spelling(string text)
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
}

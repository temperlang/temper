namespace SealedTypes;

public class Word : IToken
{
    private readonly string text;

    public Word(string text)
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

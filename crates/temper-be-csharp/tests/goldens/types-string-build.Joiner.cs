using System.Text;

namespace Build;

internal class Joiner
{
    private readonly StringBuilder parts;
    private int count;

    public Joiner(StringBuilder parts)
    {
        this.parts = parts;
        this.count = 0;
    }

    public StringBuilder Parts
    {
        get
        {
            return this.parts;
        }
    }

    private string Separated(string s)
    {
        if (this.count > 0)
        {
            this.parts.Append(", ");
        }
        this.count = this.count + 1;
        return s;
    }

    public void Add(string s)
    {
        this.parts.Append(this.Separated(s));
    }
}

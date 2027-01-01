using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Libraries;

public class Spelled
{
    private readonly Spelling spelling;

    private Spelled(Spelling spelling)
    {
        this.spelling = spelling;
    }

    public static Spelled Spell(string text)
    {
        return new Spelled(new Spelling(text));
    }

    public Spelled Louder
    {
        get
        {
            return new Spelled(new Spelling(this.spelling.Text + "!"));
        }
    }

    public IReadOnlyList<Spelled> Twice()
    {
        return Listed.Map(Listed.CreateReadOnlyList<int>(1, 2), (int n) => new Spelled(new Spelling(this.spelling.Text + n.ToString(CultureInfo.InvariantCulture))));
    }

    public string Text
    {
        get
        {
            return this.spelling.Text;
        }
    }
}

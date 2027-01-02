namespace Modules.Parts.Regex;

public class Wheel
{
    public Wheel()
    {
    }

    public int Spokes()
    {
        return RegexGlobal.Wheels() + global::TemperLang.Std.Regex.RegexGlobal.OneOrMore(global::TemperLang.Std.Regex.RegexGlobal.Dot).Min;
    }
}

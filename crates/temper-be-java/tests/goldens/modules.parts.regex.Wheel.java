package modules.parts.regex;

public final class Wheel {
    public Wheel() {}

    public int spokes() {
        return RegexGlobal.wheels() + temper.std.regex.RegexGlobal.oneOrMore(temper.std.regex.RegexGlobal.Dot).min;
    }
}

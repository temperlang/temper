using System;
using System.Globalization;
using TemperLang.Core;
using TemperLang.Std.Json;
using TemperLang.Std.Regex;
using TemperLang.Std.Temporal;

namespace Panics;

public static class PanicsGlobal
{
    internal static int? Positive(int n)
    {
        if (n > 0)
        {
            return null;
        }
        return n;
    }

    internal static int Explode(int n)
    {
        if (n > 0)
        {
            throw Core.Panic("panic");
        }
        return n;
    }

    internal static double? ParseFloat64(string s)
    {
        string trimmed = s.Trim();
        if (trimmed.StartsWith('.') || trimmed.EndsWith('.'))
        {
            return null;
        }
        return trimmed switch
        {
            "Infinity" => double.PositiveInfinity,
            "-Infinity" => double.NegativeInfinity,
            _ => double.TryParse(
                trimmed,
                global::System.Globalization.NumberStyles.Float,
                global::System.Globalization.CultureInfo.InvariantCulture,
                out double d) ? d : null,
        };
    }

    static PanicsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Panics");
        int zero;
        int? subject = Positive(0);
        zero = subject == null ? -1 : subject.Value;
        int a;
        int? subject2 = Positive(1);
        a = subject2 == null ? -1 : subject2.Value;
        int e;
        int? subject3 = Core.ToInt("nope");
        e = subject3 == null ? -5 : subject3.Value;
        double f;
        double? subject4 = ParseFloat64("x");
        f = subject4 == null ? -6.0 : subject4.Value;
        Regex digits = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false), 1, null, false)).Compiled();
        string h;
        string? subject5;
        Group? subject6;
        Match? subject7 = digits.Find("none");
        subject6 = subject7 == null ? null : subject7.Full;
        subject5 = subject6 == null ? null : subject6.Value;
        h = subject5 == null ? "no digits" : subject5;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{zero} {a} {e} {(Float64.Compare(f, -6.0) == 0 ? "true" : "false")} {h}"));
        long k;
        long? subject8 = Core.ToInt64("zz");
        k = subject8 == null ? -7L : subject8.Value;
        int l;
        int? subject9 = Core.ToInt("99999999999");
        l = subject9 == null ? -8 : subject9.Value;
        int m;
        int? subject10 = Float64.ToInt(1e20);
        m = subject10 == null ? -9 : subject10.Value;
        int n;
        int? subject11 = Core.ToInt(5000000000L);
        n = subject11 == null ? -10 : subject11.Value;
        string t;
        string? subject12;
        DateTime? subject13 = TemporalSupport.FromIsoString("2023-13-01");
        subject12 = subject13 == null ? null : subject13.Value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);
        t = subject12 == null ? "bad date" : subject12;
        string u = JsonGlobal.ParseJson("[1,") == null ? "bad json" : "parsed";
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{k} {l} {m} {n} {t} {u}"));
        console.Log("panicking");
        int p = Explode(1);
        console.Log("after the panic " + p.ToString(CultureInfo.InvariantCulture));
    }
}

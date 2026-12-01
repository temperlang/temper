using System;
using System.Globalization;
using TemperLang.Core;

namespace Basics;

public static class BasicsGlobal
{
    internal static readonly ILoggingConsole console;

    internal static bool Gt(double a, double b)
    {
        return Float64.Compare(a, b) > 0;
    }

    internal static bool Lt(double a, double b)
    {
        return Float64.Compare(a, b) < 0;
    }

    internal static bool Eq(double a, double b)
    {
        return Float64.Compare(a, b) == 0;
    }

    internal static bool Neq(double a, double b)
    {
        return Float64.Compare(a, b) != 0;
    }

    internal static double Add(double a, double b)
    {
        return a + b;
    }

    internal static void CheckParse(string @string)
    {
        string converted;
        string? subject;
        double? subject2 = ParseFloat64(@string);
        subject = subject2 == null ? null : FormatFloat64(subject2.Value);
        converted = subject == null ? "failed" : subject;
        console.Log("Parse " + @string + " -> " + converted);
    }

    internal static void CheckTiny(string @string)
    {
        double? parsed = ParseFloat64(@string);
        string positive = parsed == null ? "failed" : Float64.Compare(parsed.Value, 0.0) > 0 ? "true" : "false";
        console.Log("Parse " + @string + " > 0 -> " + positive);
    }

    internal static string FormatFloat64(double d)
    {
        if (double.IsInfinity(d))
        {
            return d < 0 ? "-Infinity" : "Infinity";
        }
        if (double.IsNaN(d))
        {
            return "NaN";
        }
        string s = d.ToString(global::System.Globalization.CultureInfo.InvariantCulture);
        int e = s.IndexOf('E', global::System.StringComparison.Ordinal);
        string main = e == -1 ? s : s[..e];
        string frac = main.Contains('.', global::System.StringComparison.Ordinal) ? "" : ".0";
        string exp = e == -1 ? "" : string.Concat("e", global::System.MemoryExtensions.AsSpan(s, e + 1));
        return main + frac + exp;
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

    static BasicsGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Basics");
        double negativeZero = -0.0;
        double zero = 0.0;
        double one = 1.0;
        double two = 2.0;
        double three = 3.0;
        if (Gt(one, zero))
        {
            console.Log("greater than");
        }
        if (Lt(zero, one))
        {
            console.Log("less than");
        }
        if (Eq(zero, one))
        {
            console.Log("equality is wrong");
        }
        if (Neq(zero, one))
        {
            console.Log("inequality");
        }
        console.Log(FormatFloat64(zero));
        if (Neq(negativeZero, zero))
        {
            console.Log("zeroes not equal");
        }
        if (Lt(negativeZero, zero))
        {
            console.Log("negZero < zero");
        }
        if (Float64.Compare(zero - zero, zero) == 0)
        {
            console.Log("zero subtraction");
        }
        if (Float64.Compare(zero + zero, zero) == 0)
        {
            console.Log("zero addition");
        }
        if (Float64.Compare(negativeZero - zero, negativeZero) == 0)
        {
            console.Log("negative zero minus zero is negative");
        }
        if (Float64.Compare(negativeZero + zero, zero) == 0)
        {
            console.Log("negative zero plus zero is positive");
        }
        if (Float64.Compare(zero - negativeZero, zero) == 0)
        {
            console.Log("zero minus negative zero is zero");
        }
        if (Float64.Compare(zero + negativeZero, zero) == 0)
        {
            console.Log("zero plus negative zero is zero");
        }
        if (Float64.Compare(negativeZero - negativeZero, zero) == 0)
        {
            console.Log("negative zero minus negative zero is zero");
        }
        if (Float64.Compare(negativeZero + negativeZero, negativeZero) == 0)
        {
            console.Log("negative zero plus negative zero is negative zero");
        }
        console.Log(FormatFloat64(negativeZero));
        double third = one / three;
        double half = one / two;
        double twoThirds = two / three;
        if (Gt(third, half))
        {
            console.Log("oops third > half");
        }
        if (Gt(half, twoThirds))
        {
            console.Log("oops half > twoThirds");
        }
        if (Neq(third * two, twoThirds))
        {
            console.Log("misaligned multiplication");
        }
        if (Neq(Add(third, twoThirds), one))
        {
            console.Log("doesn't add back up");
        }
        console.Log(FormatFloat64(half));
        console.Log(FormatFloat64(Math.Pow(4.0, -half)));
        console.Log(FormatFloat64(third));
        console.Log(FormatFloat64(twoThirds));
        console.Log(FormatFloat64(one));
        double almostBig = 1e25 * one;
        console.Log(FormatFloat64(almostBig));
        double big = 99999999999999.0 * 999999999999.0;
        console.Log(FormatFloat64(big));
        double bigger = big * big * big * big * big * big * big * big;
        console.Log(FormatFloat64(bigger));
        double middling = -1500.0 * one;
        console.Log(FormatFloat64(middling) + " " + FormatFloat64(1000000.0 * one) + " " + FormatFloat64(9999999.0 * one) + " " + FormatFloat64(0.001 * one));
        console.Log(FormatFloat64(1e21 * one) + " " + FormatFloat64(1.5e-10 * one) + " " + FormatFloat64(2e23 * one));
        double biggest = bigger * bigger * bigger * bigger * bigger * bigger;
        console.Log("biggest " + FormatFloat64(biggest));
        double tiniest = one / biggest;
        console.Log("tiniest " + FormatFloat64(tiniest));
        double negativeInfinity = biggest * -1.0;
        console.Log("negative infinity " + FormatFloat64(negativeInfinity));
        double infinity = double.PositiveInfinity;
        console.Log(FormatFloat64(infinity));
        console.Log("processed an infinity");
        double nan = double.NaN;
        console.Log(FormatFloat64(nan));
        if (Float64.Compare(nan, infinity) > 0)
        {
            console.Log("NaN is biggest");
        }
        else
        {
            console.Log("Infinity is biggest");
        }
        console.Log("NaN == NaN? " + (Float64.Compare(nan, double.NaN) == 0 ? "true" : "false"));
        console.Log("Int to float: " + FormatFloat64((double)(int)two));
        console.Log("Positive to int: " + ((int)(4.9 * one)).ToString(CultureInfo.InvariantCulture));
        console.Log("Negative to int: " + ((int)(-4.9 * one)).ToString(CultureInfo.InvariantCulture));
        string? subject1;
        int? subject2 = Float64.ToInt(infinity);
        subject1 = subject2 == null ? null : subject2.Value.ToString(CultureInfo.InvariantCulture);
        console.Log("Infinity to int: " + (subject1 == null ? "no" : subject1));
        string? subject3;
        int? subject4 = Float64.ToInt(double.NaN);
        subject3 = subject4 == null ? null : subject4.Value.ToString(CultureInfo.InvariantCulture);
        console.Log("NaN to int: " + (subject3 == null ? "no" : subject3));
        long oneInt64 = (long)one;
        long notSoBig = 2147483647L * oneInt64;
        long notSoSmall = -2147483648L * oneInt64;
        long slightlyBigger = (long)((double)notSoBig + 1.5);
        long slightlySmaller = (long)((double)notSoSmall - 1.5);
        long? subject5 = Float64.ToInt64(one);
        long tooBigForFloat64 = 9007199254740992L * (subject5 == null ? 0L : subject5.Value);
        double okToConvert64 = (double)(tooBigForFloat64 - 1L);
        double sneakyBig = okToConvert64 + 1.0;
        console.Log("Bigger to Int64: " + slightlyBigger.ToString(CultureInfo.InvariantCulture));
        console.Log("Smaller to Int64: " + slightlySmaller.ToString(CultureInfo.InvariantCulture));
        console.Log("Barely ok to Int64: " + ((long)okToConvert64).ToString(CultureInfo.InvariantCulture));
        string? subject6;
        long? subject7 = Float64.ToInt64(sneakyBig);
        subject6 = subject7 == null ? null : subject7.Value.ToString(CultureInfo.InvariantCulture);
        console.Log("Sneaky big to Int64: " + (subject6 == null ? "no" : subject6));
        string? subject8;
        double? subject9 = Float64.ToFloat64(tooBigForFloat64);
        subject8 = subject9 == null ? null : FormatFloat64(subject9.Value);
        console.Log("Too big Int64 to Float64: " + (subject8 == null ? "no" : subject8));
        string? subject10;
        long? subject11 = Float64.ToInt64(infinity);
        subject10 = subject11 == null ? null : subject11.Value.ToString(CultureInfo.InvariantCulture);
        console.Log("Infinity to Int64: " + (subject10 == null ? "no" : subject10));
        string? subject12;
        long? subject13 = Float64.ToInt64(double.NaN);
        subject12 = subject13 == null ? null : subject13.Value.ToString(CultureInfo.InvariantCulture);
        console.Log("NaN to Int64: " + (subject12 == null ? "no" : subject12));
        CheckParse("-1.5");
        CheckParse("-0");
        CheckParse("2.0");
        CheckParse("2");
        CheckParse(" 2 ");
        CheckParse("5e-1");
        CheckParse("NaN");
        CheckParse("-Infinity");
        CheckTiny("2.225e-308");
        CheckTiny("5e-324");
        CheckParse("1e-400");
        CheckParse("-1e-400");
        CheckParse("2.");
        CheckParse(".2");
        CheckParse("2.0.0");
        CheckParse("-inf");
        CheckParse("totally");
    }
}

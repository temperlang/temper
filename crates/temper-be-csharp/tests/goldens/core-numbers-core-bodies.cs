using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace CoreNumbers;

public static class CoreNumbersGlobal
{
    internal static readonly IReadOnlyList<int> digits;

    internal static double Float64_FromFloat32_Bits(int bits)
    {
        int exponent = (bits >> 23) & 255;
        double fraction = (double)(bits & 8388607);
        double magnitude = double.PositiveInfinity;
        if (exponent == 255 && Float64.Compare(fraction, 0.0) != 0)
        {
            return double.NaN;
        }
        if (exponent != 255)
        {
            double p1 = 2.0;
            double p2 = p1 * p1;
            double p4 = p2 * p2;
            double p8 = p4 * p4;
            double p16 = p8 * p8;
            double p32 = p16 * p16;
            double p64 = p32 * p32;
            double p128 = p64 * p64;
            double h1 = 0.5;
            double h4 = h1 * h1 * h1 * h1;
            double h16 = h4 * h4 * h4 * h4;
            double h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
            int scale = exponent;
            magnitude = fraction;
            if (exponent != 0)
            {
                magnitude = fraction + p16 * p4 * p2 * p1;
                scale = scale - 1;
            }
            magnitude = magnitude * (h128 * h16 * h4 * h1);
            if (scale >= 128)
            {
                magnitude = magnitude * p128;
                scale = scale - 128;
            }
            if (scale >= 64)
            {
                magnitude = magnitude * p64;
                scale = scale - 64;
            }
            if (scale >= 32)
            {
                magnitude = magnitude * p32;
                scale = scale - 32;
            }
            if (scale >= 16)
            {
                magnitude = magnitude * p16;
                scale = scale - 16;
            }
            if (scale >= 8)
            {
                magnitude = magnitude * p8;
                scale = scale - 8;
            }
            if (scale >= 4)
            {
                magnitude = magnitude * p4;
                scale = scale - 4;
            }
            if (scale >= 2)
            {
                magnitude = magnitude * p2;
                scale = scale - 2;
            }
            if (scale >= 1)
            {
                magnitude = magnitude * p1;
            }
        }
        if (bits < 0)
        {
            return -magnitude;
        }
        else
        {
            return magnitude;
        }
    }

    internal static int Float64_ToFloat32_Bits(double float64)
    {
        if (Float64.Compare(float64, double.NaN) == 0)
        {
            return 2143289344;
        }
        int sign = 0;
        double a = float64;
        if (Float64.Compare(a, 0.0) < 0)
        {
            sign = unchecked(-2147483647 - 1);
            a = -a;
        }
        double p1 = 2.0;
        double p2 = p1 * p1;
        double p4 = p2 * p2;
        double p8 = p4 * p4;
        double p16 = p8 * p8;
        double p32 = p16 * p16;
        double p64 = p32 * p32;
        double p128 = p64 * p64;
        if (Float64.Compare(a, p128) >= 0)
        {
            return sign | 2139095040;
        }
        double whole = p32 * p16 * p4;
        if (Float64.Compare(a * p128, p2) < 0)
        {
            double units = a * p128 * p16 * p4 * p1;
            return sign | (int)(units + whole - whole);
        }
        double h1 = 0.5;
        double h2 = h1 * h1;
        double h4 = h2 * h2;
        double h8 = h4 * h4;
        double h16 = h8 * h8;
        double h32 = h16 * h16;
        double h64 = h32 * h32;
        double h128 = h64 * h64;
        double m = a * p128 * h2;
        double exponent = -126.0;
        if (Float64.Compare(m, p128) >= 0)
        {
            m = m * h128;
            exponent = exponent + 128.0;
        }
        if (Float64.Compare(m, p64) >= 0)
        {
            m = m * h64;
            exponent = exponent + 64.0;
        }
        if (Float64.Compare(m, p32) >= 0)
        {
            m = m * h32;
            exponent = exponent + 32.0;
        }
        if (Float64.Compare(m, p16) >= 0)
        {
            m = m * h16;
            exponent = exponent + 16.0;
        }
        if (Float64.Compare(m, p8) >= 0)
        {
            m = m * h8;
            exponent = exponent + 8.0;
        }
        if (Float64.Compare(m, p4) >= 0)
        {
            m = m * h4;
            exponent = exponent + 4.0;
        }
        if (Float64.Compare(m, p2) >= 0)
        {
            m = m * h2;
            exponent = exponent + 2.0;
        }
        if (Float64.Compare(m, p1) >= 0)
        {
            m = m * h1;
            exponent = exponent + 1.0;
        }
        double unit = p16 * p4 * p2 * p1;
        double significand = m * unit + whole - whole;
        return sign | (int)((exponent + 126.0) * unit + significand);
    }

    internal static double Float64_RoundToFloat32(double float64)
    {
        return Float64_FromFloat32_Bits(Float64_ToFloat32_Bits(float64));
    }

    internal static int From(int index)
    {
        return Listed.ReduceFromIndex(digits, 100, index, (int s, int n) => s * 10 + n);
    }

    internal static string BitsHex(double x)
    {
        return Core.ConvertToString(Float64.ToBits(x), 16);
    }

    internal static bool BackFromBits(double x)
    {
        return Float64.Compare(BitConverter.Int64BitsToDouble(Float64.ToBits(x)), x) == 0;
    }

    static CoreNumbersGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("CoreNumbers");
        int one = 1;
        int big = 2147483647 * one;
        int small = -2147483648 * one;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{big + 1} {small - 1} {one + 1} {one - 1} {small + 1} {big - 1}"));
        long one64 = (long)one;
        long big64 = 9223372036854775807L * one64;
        long small64 = -big64 - one64;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{big64 + 1L} {small64 - 1L} {one64 - 1L}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{big64 * (one64 + one64)} {small64 - one64} {small64 * small64}"));
        int zero = one - one;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{Math.Sign(big)} {Math.Sign(small)} {Math.Sign(zero)} {Math.Sign(one)} {Math.Sign(zero - one)} {Math.Sign(small + 1)}"));
        digits = Listed.CreateReadOnlyList<int>(1, 2, 3);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{From(0)} {From(1)} {From(3)} {From(7)}"));
        double inf = 1e308 * 10.0;
        double nan = inf - inf;
        double ninf = 0.0 - inf;
        console.Log((Float64.Near(nan, nan) ? "true" : "false") + " " + (Float64.Near(inf, inf) ? "true" : "false") + " " + (Float64.Near(ninf, ninf) ? "true" : "false") + " " + (Float64.Near(nan, 1.0) ? "true" : "false") + " " + (Float64.Near(1.0, nan) ? "true" : "false"));
        console.Log((Float64.Near(inf, 1.0) ? "true" : "false") + " " + (Float64.Near(inf, ninf) ? "true" : "false") + " " + (Float64.Near(inf, 1.0, 0.0, 0.0) ? "true" : "false") + " " + (Float64.Near(inf, inf, 0.0, 0.0) ? "true" : "false") + " " + (Float64.Near(inf, 1.0, 1.0, inf) ? "true" : "false") + " " + (Float64.Near(1.0, ninf, 1.0, inf) ? "true" : "false"));
        console.Log((Float64.Near(1.0, 1.5, nan, 1.0) ? "true" : "false") + " " + (Float64.Near(1.0, 1.5, 1.0, nan) ? "true" : "false") + " " + (Float64.Near(1.0, 1.0, nan, nan) ? "true" : "false") + " " + (Float64.Near(-0.0, 0.0, 0.0, 0.0) ? "true" : "false"));
        console.Log((Float64.Near(1.0, 1.0 + 1e-10) ? "true" : "false") + " " + (Float64.Near(1.0, 1.1) ? "true" : "false") + " " + (Float64.Near(1.0, 1.1, 0.2) ? "true" : "false") + " " + (Float64.Near(0.0, 1e-300, 1e-9, 1e-12) ? "true" : "false"));
        console.Log((Float64.Compare(Math.Max(nan, 1.0), nan) == 0 ? "true" : "false") + " " + (Float64.Compare(Math.Max(1.0, nan), nan) == 0 ? "true" : "false") + " " + (Float64.Compare(Math.Min(nan, 1.0), nan) == 0 ? "true" : "false") + " " + (Float64.Compare(Math.Min(1.0, nan), nan) == 0 ? "true" : "false"));
        IReadOnlyList<double> bitsOf = Listed.CreateReadOnlyList<double>(1.5, -0.0, Math.Pow(2.0, -1074.0), inf);
        console.Log(Listed.Join(bitsOf, " ", (double x) => BitsHex(x)));
        console.Log(Listed.Join(bitsOf, " ", (double x) => BackFromBits(x) ? "true" : "false"));
        double read32 = Float64_FromFloat32_Bits(1051372203);
        double rounded32 = Float64_RoundToFloat32(0.3333333333333333);
        console.Log(BitsHex(read32) + " " + BitsHex(rounded32));
        console.Log(BitsHex(nan));
        console.Log(Listed.ReduceFromIndex(digits, 0, -1, (int s, int n) => s + 1).ToString(CultureInfo.InvariantCulture));
    }
}

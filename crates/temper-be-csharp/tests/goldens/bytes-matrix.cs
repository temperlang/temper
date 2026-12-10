using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using TemperLang.Core;

namespace BytesMatrix;

public static class BytesMatrixGlobal
{
    internal static readonly IReadOnlyList<int> u8s;
    internal static readonly IReadOnlyList<int> i8s;
    internal static readonly IReadOnlyList<int> u16s;
    internal static readonly IReadOnlyList<int> i16s;
    internal static readonly IReadOnlyList<int> i32s;
    internal static readonly IReadOnlyList<long> u32s;
    internal static readonly IReadOnlyList<long> i64s;
    internal static readonly IReadOnlyList<double> f32s;
    internal static readonly IReadOnlyList<double> f64s;
    internal static readonly string text;
    internal static readonly byte[] g6;
    internal static readonly byte[] g7;
    internal static readonly IReadOnlyList<double> edges;

    internal static string ToHex(byte[] b)
    {
        StringBuilder @out = new StringBuilder();
        {
            int i = 0;
            while (i < b.Length)
            {
                int v = BytesSupport.Get(b, i);
                if (v < 16)
                {
                    @out.Append('0');
                }
                @out.Append(Core.ConvertToString(v, 16));
                i = i + 1;
            }
        }
        return @out.ToString();
    }

    /// <param name="f"><c>void Consumer&lt;BytesBuilder&gt;(BytesBuilder item)</c></param>
    internal static byte[] Written(Action<BytesBuilder> f)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
        f(b);
        return BytesSupport.ToBytes(b);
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

    static BytesMatrixGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("BytesMatrix");
        byte[] bytes = Convert.FromHexString("00017f80ff80ff00017f");
        byte[] bytes2 = Convert.FromHexString("0000000000010100123434127fffff7f80000080ffffffff");
        byte[] bytes3 = Convert.FromHexString("80000080ffffffff00000000000101007fffff7f");
        byte[] bytes4 = Convert.FromHexString("8000000000000080ffffffffffffffff0000000000000000000000010100000012345678785634127fffffffffffff7f");
        byte[] bytes5 = Convert.FromHexString("0000000000000000000000010100000012345678785634128000000000000080ffffffffffffffff");
        byte[] bytes6 = Convert.FromHexString("8000000000000000000000000000008080000000000000000000000000000080ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff000000000000000000000000000000000000000000000000000000000000000000000000000000010100000000000000000000000000000101000000000000000123456789abcdefefcdab89674523010123456789abcdefefcdab89674523017fffffffffffffffffffffffffffff7f7fffffffffffffffffffffffffffff7f");
        byte[] bytes7 = Convert.FromHexString("000000000000000080000000000000803f8000000000803fbfc000000000c0bf3eaaaaababaaaa3e7f7fffffffff7f7f008000000000800000000001010000007f8000000000807fff800000000080ff7fc000000000c07f");
        byte[] bytes8 = Convert.FromHexString("00000000000000000000000000000000800000000000000000000000000000803ff0000000000000000000000000f03fbff8000000000000000000000000f8bf3fd5555555555555555555555555d53f7fefffffffffffffffffffffffffef7f00100000000000000000000000001000000000000000000101000000000000007ff0000000000000000000000000f07ffff0000000000000000000000000f0ff7ff8000000000000000000000000f87f");
        byte[] bytes9 = Convert.FromHexString("41007fc280dfbfe0a080ed9fbfee8080efbfbdefbfbff0908080f48fbfbf");
        int int32Min = unchecked(-2147483647 - 1);
        long int64Min = unchecked(-9223372036854775807L - 1L);
        double two = 2.0;
        u8s = Listed.CreateReadOnlyList<int>(0, 1, 127, 128, 255);
        i8s = Listed.CreateReadOnlyList<int>(-128, -1, 0, 1, 127);
        u16s = Listed.CreateReadOnlyList<int>(0, 1, 4660, 32767, 32768, 65535);
        i16s = Listed.CreateReadOnlyList<int>(-32768, -1, 0, 1, 32767);
        i32s = Listed.CreateReadOnlyList<int>(int32Min, -1, 0, 1, 305419896, 2147483647);
        u32s = Listed.CreateReadOnlyList<long>(0L, 1L, 305419896L, 2147483648L, 4294967295L);
        i64s = Listed.CreateReadOnlyList<long>(int64Min, -1L, 0L, 1L, 81985529216486895L, 9223372036854775807L);
        f32s = Listed.CreateReadOnlyList<double>(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - Math.Pow(two, -23.0)) * Math.Pow(two, 127.0), Math.Pow(two, -126.0), Math.Pow(two, -149.0), double.PositiveInfinity, double.NegativeInfinity, double.NaN);
        f64s = Listed.CreateReadOnlyList<double>(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - Math.Pow(two, -52.0)) * Math.Pow(two, 1023.0), Math.Pow(two, -1022.0), Math.Pow(two, -1074.0), double.PositiveInfinity, double.NegativeInfinity, double.NaN);
        text = "A\0\u007F\u0080߿ࠀ퟿\uE000�\uFFFF𐀀\U0010FFFF";
        void fn(BytesBuilder b)
        {
            {
                int length = u8s.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(u8s, i);
                    i = i + 1;
                    BytesSupport.AppendU8(b, v);
                }
            }
            {
                int length = i8s.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(i8s, i);
                    i = i + 1;
                    BytesSupport.AppendI8(b, v);
                }
            }
        }
        void fn2(BytesBuilder b)
        {
            {
                int length = u16s.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(u16s, i);
                    i = i + 1;
                    BytesSupport.AppendU16Be(b, v);
                    BytesSupport.AppendU16Le(b, v);
                }
            }
        }
        void fn3(BytesBuilder b)
        {
            {
                int length = i16s.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(i16s, i);
                    i = i + 1;
                    BytesSupport.AppendI16Be(b, v);
                    BytesSupport.AppendI16Le(b, v);
                }
            }
        }
        void fn4(BytesBuilder b)
        {
            {
                int length = i32s.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(i32s, i);
                    i = i + 1;
                    BytesSupport.AppendI32Be(b, v);
                    BytesSupport.AppendI32Le(b, v);
                }
            }
        }
        void fn5(BytesBuilder b)
        {
            {
                int length = u32s.Count;
                int i = 0;
                while (i < length)
                {
                    long v = Listed.Get(u32s, i);
                    i = i + 1;
                    BytesSupport.AppendU32Be(b, v);
                    BytesSupport.AppendU32Le(b, v);
                }
            }
        }
        void fn6(BytesBuilder b)
        {
            {
                int length = i64s.Count;
                int i = 0;
                while (i < length)
                {
                    long v = Listed.Get(i64s, i);
                    i = i + 1;
                    BytesSupport.AppendI64Be(b, v);
                    BytesSupport.AppendI64Le(b, v);
                    BytesSupport.AppendI64Be(b, v);
                    BytesSupport.AppendI64Le(b, v);
                }
            }
        }
        void fn7(BytesBuilder b)
        {
            {
                int length = f32s.Count;
                int i = 0;
                while (i < length)
                {
                    double v = Listed.Get(f32s, i);
                    i = i + 1;
                    BytesSupport.AppendF32Be(b, v);
                    BytesSupport.AppendF32Le(b, v);
                }
            }
        }
        void fn8(BytesBuilder b)
        {
            {
                int length = f64s.Count;
                int i = 0;
                while (i < length)
                {
                    double v = Listed.Get(f64s, i);
                    i = i + 1;
                    BytesSupport.AppendF64Be(b, v);
                    BytesSupport.AppendF64Le(b, v);
                }
            }
        }
        IReadOnlyList<byte[]> groups = Listed.CreateReadOnlyList<byte[]>(Written(fn), Written(fn2), Written(fn3), Written(fn4), Written(fn5), Written(fn6), Written(fn7), Written(fn8), Written((BytesBuilder b) => BytesSupport.AppendUtf8(b, text)));
        {
            int length = groups.Count;
            int i2 = 0;
            while (i2 < length)
            {
                byte[] g = Listed.Get(groups, i2);
                i2 = i2 + 1;
                console.Log(ToHex(g));
            }
        }
        IReadOnlyList<byte[]> goldens = Listed.CreateReadOnlyList<byte[]>(bytes, bytes2, bytes3, bytes4, bytes5, bytes6, bytes7, bytes8, bytes9);
        bool same = true;
        {
            int i = 0;
            while (i < groups.Count)
            {
                same = same && BytesSupport.Eq(Listed.Get(groups, i), Listed.Get(goldens, i));
                i = i + 1;
            }
        }
        console.Log("same " + (same ? "true" : "false"));
        StringBuilder line = new StringBuilder();
        byte[] g0 = Listed.Get(goldens, 0);
        {
            int at = 0;
            while (at < 5)
            {
                line.Append(" " + BytesSupport.Get(g0, at).ToString(CultureInfo.InvariantCulture));
                at = at + 1;
            }
        }
        {
            int at2 = 5;
            while (at2 < 10)
            {
                line.Append(" " + BytesSupport.GetI8(g0, at2).ToString(CultureInfo.InvariantCulture));
                at2 = at2 + 1;
            }
        }
        console.Log("u8 i8:" + line.ToString());
        byte[] g1 = Listed.Get(goldens, 1);
        StringBuilder u16Line = new StringBuilder();
        {
            int at3 = 0;
            while (at3 < g1.Length)
            {
                u16Line.Append(string.Create(CultureInfo.InvariantCulture, $" {BytesSupport.GetU16Be(g1, at3)}/{BytesSupport.GetU16Le(g1, at3 + 2)}"));
                at3 = at3 + 4;
            }
        }
        console.Log("u16:" + u16Line.ToString());
        byte[] g2 = Listed.Get(goldens, 2);
        StringBuilder i16Line = new StringBuilder();
        {
            int at4 = 0;
            while (at4 < g2.Length)
            {
                i16Line.Append(string.Create(CultureInfo.InvariantCulture, $" {BytesSupport.GetI16Be(g2, at4)}/{BytesSupport.GetI16Le(g2, at4 + 2)}"));
                at4 = at4 + 4;
            }
        }
        console.Log("i16:" + i16Line.ToString());
        byte[] g3 = Listed.Get(goldens, 3);
        StringBuilder i32Line = new StringBuilder();
        {
            int at5 = 0;
            while (at5 < g3.Length)
            {
                i32Line.Append(string.Create(CultureInfo.InvariantCulture, $" {BytesSupport.GetI32Be(g3, at5)}/{BytesSupport.GetI32Le(g3, at5 + 4)}"));
                at5 = at5 + 8;
            }
        }
        console.Log("i32:" + i32Line.ToString());
        byte[] g4 = Listed.Get(goldens, 4);
        StringBuilder u32Line = new StringBuilder();
        {
            int at6 = 0;
            while (at6 < g4.Length)
            {
                u32Line.Append(string.Create(CultureInfo.InvariantCulture, $" {BytesSupport.GetU32Be(g4, at6)}/{BytesSupport.GetU32Le(g4, at6 + 4)}"));
                at6 = at6 + 8;
            }
        }
        console.Log("u32:" + u32Line.ToString());
        byte[] g5 = Listed.Get(goldens, 5);
        StringBuilder i64Line = new StringBuilder();
        {
            int at7 = 0;
            while (at7 < g5.Length)
            {
                i64Line.Append(string.Create(CultureInfo.InvariantCulture, $" {BytesSupport.GetI64Be(g5, at7)}/{BytesSupport.GetI64Le(g5, at7 + 8)}/{BytesSupport.GetI64Be(g5, at7 + 16)}/{BytesSupport.GetI64Le(g5, at7 + 24)}"));
                at7 = at7 + 32;
            }
        }
        console.Log("i64 u64:" + i64Line.ToString());
        g6 = Listed.Get(goldens, 6);
        void fn10(BytesBuilder b)
        {
            {
                int at = 0;
                while (at < g6.Length)
                {
                    BytesSupport.AppendF32Be(b, BytesSupport.GetF32Be(g6, at));
                    BytesSupport.AppendF32Le(b, BytesSupport.GetF32Le(g6, at + 4));
                    at = at + 8;
                }
            }
        }
        byte[] f32Back = Written(fn10);
        g7 = Listed.Get(goldens, 7);
        void fn11(BytesBuilder b)
        {
            {
                int at = 0;
                while (at < g7.Length)
                {
                    BytesSupport.AppendF64Be(b, BytesSupport.GetF64Be(g7, at));
                    BytesSupport.AppendF64Le(b, BytesSupport.GetF64Le(g7, at + 8));
                    at = at + 16;
                }
            }
        }
        byte[] f64Back = Written(fn11);
        console.Log("f32 " + (BytesSupport.Eq(f32Back, g6) ? "true" : "false") + " " + FormatFloat64(BytesSupport.GetF32Be(g6, 16)) + " " + FormatFloat64(BytesSupport.GetF32Le(g6, 28)) + " f64 " + (BytesSupport.Eq(f64Back, g7) ? "true" : "false") + " " + FormatFloat64(BytesSupport.GetF64Be(g7, 48)));
        string decoded;
        try
        {
            decoded = BytesSupport.FromUtf8(Listed.Get(goldens, 8));
        }
        catch
        {
            decoded = "invalid";
        }
        StringBuilder codes = new StringBuilder();
        {
            int i3 = 0;
            while (StringUtil.HasIndex(decoded, i3))
            {
                int c = StringUtil.Get(decoded, i3);
                i3 = StringUtil.Next(decoded, i3);
                codes.Append(" " + Core.ConvertToString(c, 16));
            }
        }
        console.Log("utf-8 " + (decoded == text ? "true" : "false") + ":" + codes.ToString());
        double largest32 = (two - Math.Pow(two, -23.0)) * Math.Pow(two, 127.0);
        edges = Listed.CreateReadOnlyList<double>(0.3333333333333333, 1.0 + Math.Pow(two, -24.0), 1.0 + 3.0 * Math.Pow(two, -24.0), largest32 + Math.Pow(two, 102.0), largest32 + Math.Pow(two, 103.0), -0.0, double.PositiveInfinity, double.NegativeInfinity, double.NaN);
        void fn12(BytesBuilder b)
        {
            {
                int length = edges.Count;
                int i = 0;
                while (i < length)
                {
                    double x = Listed.Get(edges, i);
                    i = i + 1;
                    BytesSupport.AppendI32Be(b, Float64.ToFloat32Bits(x));
                }
            }
        }
        console.Log(ToHex(Written(fn12)));
        void fn13(BytesBuilder b)
        {
            {
                int length = edges.Count;
                int i = 0;
                while (i < length)
                {
                    double x = Listed.Get(edges, i);
                    i = i + 1;
                    BytesSupport.AppendF64Be(b, Float64.RoundToFloat32(x));
                }
            }
        }
        console.Log(ToHex(Written(fn13)));
    }
}

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using TemperLang.Core;

namespace Bytes;

public static class BytesGlobal
{
    internal static readonly int int32Min;
    internal static readonly long int64Min;
    internal static readonly double two;
    internal static readonly double largest;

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
    internal static byte[] Built(Action<BytesBuilder> f)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
        f(b);
        return BytesSupport.ToBytes(b);
    }

    internal static string Codes(string s)
    {
        StringBuilder @out = new StringBuilder();
        {
            int i = 0;
            while (StringUtil.HasIndex(s, i))
            {
                int c = StringUtil.Get(s, i);
                i = StringUtil.Next(s, i);
                @out.Append(" " + Core.ConvertToString(c, 16));
            }
        }
        return @out.ToString();
    }

    internal static byte[] Bad(IReadOnlyList<int> values)
    {
        void fn(BytesBuilder b)
        {
            {
                int length = values.Count;
                int i = 0;
                while (i < length)
                {
                    int v = Listed.Get(values, i);
                    i = i + 1;
                    BytesSupport.AppendU8(b, v);
                }
            }
        }
        return Built(fn);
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

    static BytesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Bytes");
        byte[] bytes2 = Convert.FromHexString("00ff7f");
        byte[] bytes3 = Convert.FromHexString("cafe");
        byte[] bytes4 = Convert.FromHexString("000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff");
        void fn(BytesBuilder b)
        {
            BytesSupport.AppendU8(b, 97);
            BytesSupport.AppendU8(b, 98);
            BytesSupport.AppendU8(b, 99);
        }
        byte[] abc = Built(fn);
        byte[] same = Built((BytesBuilder b) => BytesSupport.AppendUtf8(b, "abc"));
        byte[] joined = BytesSupport.Concat(Listed.CreateReadOnlyList<byte[]>(BytesSupport.Slice(abc, 0, 1), BytesSupport.Slice(abc, 1, 3)));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{abc.Length} {BytesSupport.Get(abc, 0)} {BytesSupport.Get(abc, 2)} {ToHex(BytesSupport.Slice(abc, 1, 9))} [{ToHex(BytesSupport.Slice(abc, 2, 1))}]"));
        console.Log((BytesSupport.Eq(abc, same) ? "true" : "false") + " " + (BytesSupport.Eq(abc, joined) ? "true" : "false") + " " + (BytesSupport.Eq(abc, BytesSupport.Slice(abc, 0, 2)) ? "true" : "false") + " " + (!BytesSupport.Eq(abc, same) ? "true" : "false"));
        byte[] literal = bytes2;
        void fn3(BytesBuilder b)
        {
            BytesSupport.AppendU8(b, 0);
            BytesSupport.AppendU8(b, 255);
            BytesSupport.AppendU8(b, 127);
        }
        console.Log((BytesSupport.Eq(literal, Built(fn3)) ? "true" : "false") + " " + ToHex(bytes3));
        byte[] every = bytes4;
        void fn4(BytesBuilder b)
        {
            {
                int i = 0;
                while (i < 256)
                {
                    BytesSupport.AppendU8(b, i);
                    i = i + 1;
                }
            }
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{every.Length} {BytesSupport.Get(every, 0)} {BytesSupport.Get(every, 127)} {BytesSupport.Get(every, 255)} {(BytesSupport.Eq(every, Built(fn4)) ? "true" : "false")}"));
        BytesBuilder b = BytesSupport.NewBuilder();
        BytesSupport.AppendU8(b, 1);
        byte[] first = BytesSupport.ToBytes(b);
        BytesSupport.SetU8(b, 0, 2);
        BytesSupport.AppendU16Be(b, 0);
        BytesSupport.AppendUtf8(b, "hi");
        BytesSupport.SetU16Be(b, 1, b.Length - 3);
        console.Log(ToHex(first) + " " + ToHex(BytesSupport.ToBytes(b)));
        void fn5(BytesBuilder b)
        {
            BytesSupport.AppendU8(b, 0);
            BytesSupport.AppendU8(b, 255);
            BytesSupport.AppendI8(b, -128);
            BytesSupport.AppendI8(b, 127);
        }
        console.Log(ToHex(Built(fn5)));
        void fn6(BytesBuilder b)
        {
            BytesSupport.AppendU16Be(b, 4660);
            BytesSupport.AppendU16Le(b, 4660);
            BytesSupport.AppendU16Le(b, 65535);
        }
        console.Log(ToHex(Built(fn6)));
        void fn7(BytesBuilder b)
        {
            BytesSupport.AppendI16Be(b, -2);
            BytesSupport.AppendI16Le(b, -32768);
            BytesSupport.AppendI16Be(b, 32767);
        }
        console.Log(ToHex(Built(fn7)));
        int32Min = unchecked(-2147483647 - 1);
        void fn8(BytesBuilder b)
        {
            BytesSupport.AppendI32Be(b, int32Min);
            BytesSupport.AppendI32Le(b, int32Min);
            BytesSupport.AppendI32Be(b, 2147483647);
        }
        console.Log(ToHex(Built(fn8)));
        void fn9(BytesBuilder b)
        {
            BytesSupport.AppendU32Be(b, 4294967295L);
            BytesSupport.AppendU32Le(b, 16909060L);
        }
        console.Log(ToHex(Built(fn9)));
        int64Min = unchecked(-9223372036854775807L - 1L);
        void fn10(BytesBuilder b)
        {
            BytesSupport.AppendI64Be(b, int64Min);
            BytesSupport.AppendI64Le(b, 9223372036854775807L);
        }
        console.Log(ToHex(Built(fn10)));
        void fn11(BytesBuilder b)
        {
            BytesSupport.AppendI64Be(b, -1L);
            BytesSupport.AppendI64Le(b, 72623859790382856L);
        }
        console.Log(ToHex(Built(fn11)));
        void fn12(BytesBuilder b)
        {
            BytesSupport.AppendU8(b, 128);
            BytesSupport.AppendU16Le(b, 65534);
            BytesSupport.AppendU32Be(b, 4294967295L);
            BytesSupport.AppendI64Le(b, int64Min);
            BytesSupport.AppendI64Be(b, -1L);
        }
        byte[] w = Built(fn12);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{BytesSupport.Get(w, 0)} {BytesSupport.GetI8(w, 0)} {BytesSupport.GetU16Le(w, 1)} {BytesSupport.GetI16Le(w, 1)} {BytesSupport.GetU16Be(w, 1)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{BytesSupport.GetU32Be(w, 3)} {BytesSupport.GetI32Be(w, 3)} {BytesSupport.GetU32Le(w, 3)}"));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{BytesSupport.GetI64Le(w, 7)} {BytesSupport.GetI64Be(w, 7)} {BytesSupport.GetI64Be(w, 15)} {BytesSupport.GetI64Le(w, 15)}"));
        two = 2.0;
        largest = (two - Math.Pow(two, -23.0)) * Math.Pow(two, 127.0);
        void fn13(BytesBuilder b)
        {
            BytesSupport.AppendF32Be(b, 0.3333333333333333);
            BytesSupport.AppendF32Be(b, 1.0 + Math.Pow(two, -24.0));
            BytesSupport.AppendF32Be(b, 1.0 + 3.0 * Math.Pow(two, -24.0));
            BytesSupport.AppendF32Be(b, largest);
            BytesSupport.AppendF32Be(b, largest + Math.Pow(two, 102.0));
            BytesSupport.AppendF32Be(b, largest + Math.Pow(two, 103.0));
            BytesSupport.AppendF32Le(b, -0.0);
            BytesSupport.AppendF32Be(b, double.PositiveInfinity);
            BytesSupport.AppendF32Be(b, double.NegativeInfinity);
            BytesSupport.AppendF32Be(b, double.NaN);
        }
        byte[] f32s = Built(fn13);
        {
            int i = 0;
            while (i < f32s.Length)
            {
                console.Log(ToHex(BytesSupport.Slice(f32s, i, i + 4)));
                i = i + 4;
            }
        }
        console.Log(FormatFloat64(BytesSupport.GetF32Be(f32s, 0)) + " " + (Float64.Compare(BytesSupport.GetF32Be(f32s, 12), largest) == 0 ? "true" : "false") + " " + FormatFloat64(BytesSupport.GetF32Le(f32s, 24)) + " " + FormatFloat64(BytesSupport.GetF32Be(f32s, 36)));
        void fn14(BytesBuilder b)
        {
            BytesSupport.AppendF64Be(b, 1.5);
            BytesSupport.AppendF64Le(b, -0.0);
            BytesSupport.AppendF64Be(b, double.NaN);
        }
        byte[] f64s = Built(fn14);
        console.Log(ToHex(f64s));
        console.Log(FormatFloat64(BytesSupport.GetF64Be(f64s, 0)) + " " + FormatFloat64(BytesSupport.GetF64Le(f64s, 8)) + " " + FormatFloat64(BytesSupport.GetF64Be(f64s, 16)));
        string text = "Aé€😀";
        byte[] utf8 = BytesSupport.ToUtf8(text);
        string @string = ToHex(utf8) + " ";
        string t1;
        try
        {
            t1 = BytesSupport.FromUtf8(utf8);
        }
        catch
        {
            t1 = "invalid";
        }
        console.Log(@string + (t1 == text ? "true" : "false"));
        {
            IReadOnlyList<IReadOnlyList<int>> list = Listed.CreateReadOnlyList<IReadOnlyList<int>>(Listed.CreateReadOnlyList<int>(192, 175), Listed.CreateReadOnlyList<int>(237, 160, 128), Listed.CreateReadOnlyList<int>(244, 144, 128, 128), Listed.CreateReadOnlyList<int>(226, 130));
            int length = list.Count;
            int i2 = 0;
            while (i2 < length)
            {
                IReadOnlyList<int> input = Listed.Get(list, i2);
                i2 = i2 + 1;
                byte[] bytes = Bad(input);
                string value = ToHex(bytes) + ": ";
                string t2;
                try
                {
                    t2 = BytesSupport.FromUtf8(bytes);
                }
                catch
                {
                    t2 = "invalid";
                }
                console.Log(value + t2 + Codes(BytesSupport.FromUtf8Lossy(bytes)));
            }
        }
        string lossy = BytesSupport.FromUtf8Lossy(Bad(Listed.CreateReadOnlyList<int>(225, 128, 226, 240, 145, 146, 241, 191, 65)));
        console.Log("lossy:" + Codes(lossy));
        BytesBuilder bothBad = BytesSupport.NewBuilder();
        BytesSupport.AppendU8(bothBad, 0);
        BytesSupport.SetU8(bothBad, 5, 300);
    }
}

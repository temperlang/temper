using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using TemperLang.Core;

namespace Layouts;

public static class LayoutsGlobal
{
    internal static readonly int intsByteSize;
    internal static readonly int wideByteSize;
    internal static readonly int pointByteSize;
    internal static readonly int shapeByteSize;
    internal static readonly byte[] shapeBytes;
    internal static readonly int markerByteSize;
    internal static readonly int ihdrByteSize;
    internal static readonly int wasmPreambleByteSize;
    internal static readonly byte[] wasmMagic;
    internal static readonly int afterByteSize;
    internal static readonly int beforeByteSize;
    internal static readonly int paddedByteSize;
    internal static readonly byte[] paddedBytes;

    internal static string Hex(byte[] b)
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

    internal static byte[] BytesOf(IReadOnlyList<int> values)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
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
        return BytesSupport.ToBytes(b);
    }

    internal static string TryShape(byte[] b)
    {
        Shape? decoded;
        try
        {
            decoded = Shape.Decode(b, 0);
        }
        catch
        {
            decoded = null;
        }
        if (decoded == null)
        {
            return "failed";
        }
        else
        {
            return Hex(decoded.Encode());
        }
    }

    internal static byte[] Changed(int at, int value)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
        BytesSupport.Append(b, shapeBytes);
        BytesSupport.SetU8(b, at, value);
        return BytesSupport.ToBytes(b);
    }

    internal static byte[] IhdrByHand(Ihdr h)
    {
        BytesBuilder @out = BytesSupport.NewBuilder();
        BytesSupport.AppendU32Be(@out, h.Width);
        BytesSupport.AppendU32Be(@out, h.Height);
        BytesSupport.AppendU8(@out, h.BitDepth);
        BytesSupport.AppendU8(@out, h.ColorType);
        BytesSupport.AppendU8(@out, h.CompressionMethod);
        BytesSupport.AppendU8(@out, h.FilterMethod);
        BytesSupport.AppendU8(@out, h.InterlaceMethod);
        return BytesSupport.ToBytes(@out);
    }

    internal static bool IsWasm(byte[] b)
    {
        if (b.Length >= wasmPreambleByteSize)
        {
            WasmPreamble t1;
            try
            {
                t1 = WasmPreamble.Decode(b, 0);
            }
            catch
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            return BytesSupport.Eq(t1.Magic, wasmMagic);
        }
        else
        {
            return false;
        }
    }

    internal static string PaddedChanged(int at)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
        BytesSupport.Append(b, paddedBytes);
        BytesSupport.SetU8(b, at, 9);
        Padded? decoded;
        try
        {
            decoded = Padded.Decode(BytesSupport.ToBytes(b), 0);
        }
        catch
        {
            decoded = null;
        }
        if (decoded == null)
        {
            return "failed";
        }
        else
        {
            return Hex(decoded.Encode());
        }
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

    static LayoutsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Layouts");
        intsByteSize = 22;
        Ints ints = new Ints(255, -128, 65535, -2, -1, 258, 4294967295L, 16909060L);
        byte[] intBytes = ints.Encode();
        console.Log("Ints " + intsByteSize.ToString(CultureInfo.InvariantCulture) + ": " + Hex(intBytes));
        Ints intsBack;
        try
        {
            intsBack = Ints.DecodeExact(intBytes);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{intsBack.A} {intsBack.B} {intsBack.C} {intsBack.D} {intsBack.E} {intsBack.F} {intsBack.G} {intsBack.H}"));
        wideByteSize = 36;
        double two = 2.0;
        double largest = (two - Math.Pow(two, -23.0)) * Math.Pow(two, 127.0);
        long int64Min = unchecked(-9223372036854775807L - 1L);
        Wide wide = new Wide(int64Min, -1L, 0.3333333333333333, 1.5, Listed.CreateReadOnlyList<double>(largest + Math.Pow(two, 102.0), -0.0));
        byte[] wideBytes = wide.Encode();
        console.Log("Wide " + wideByteSize.ToString(CultureInfo.InvariantCulture) + ": " + Hex(wideBytes));
        double top = Listed.Get(wide.E, 0);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{wide.A} {wide.B} {FormatFloat64(wide.C)} {(Float64.Compare(wide.C, 0.3333333333333333) == 0 ? "true" : "false")} {(Float64.Compare(top, largest) == 0 ? "true" : "false")}"));
        Wide wideBack;
        try
        {
            wideBack = Wide.DecodeExact(wideBytes);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log((wideBack.A == wide.A ? "true" : "false") + " " + wideBack.B.ToString(CultureInfo.InvariantCulture) + " " + (Float64.Compare(wideBack.C, wide.C) == 0 ? "true" : "false") + " " + FormatFloat64(wideBack.D) + " " + (Float64.Compare(Listed.Get(wideBack.E, 0), Listed.Get(wide.E, 0)) == 0 ? "true" : "false") + " " + FormatFloat64(Listed.Get(wideBack.E, 1)));
        BytesBuilder nans = BytesSupport.NewBuilder();
        BytesSupport.AppendI64Le(nans, 0L);
        BytesSupport.AppendI64Le(nans, 0L);
        BytesSupport.AppendU32Le(nans, 2143289345L);
        BytesSupport.AppendI64Be(nans, 9218868437227405313L);
        BytesSupport.AppendU32Be(nans, 2143289345L);
        BytesSupport.AppendU32Be(nans, 0L);
        byte[] nanBytes = BytesSupport.ToBytes(nans);
        Wide nanWide;
        try
        {
            nanWide = Wide.DecodeExact(nanBytes);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(FormatFloat64(nanWide.C) + " " + FormatFloat64(nanWide.D) + " " + FormatFloat64(Listed.Get(nanWide.E, 0)));
        console.Log(Hex(nanBytes));
        console.Log(Hex(nanWide.Encode()));
        console.Log(Hex(new Wide(0L, 0L, double.NaN, double.NaN, Listed.CreateReadOnlyList<double>(double.NaN, 0.0)).Encode()));
        pointByteSize = 4;
        shapeByteSize = 18 + pointByteSize * 3;
        Shape shape = new Shape(true, 258, new Point(-1, 2), Listed.CreateReadOnlyList<Point>(new Point(1, 0), new Point(0, -2)), BytesOf(Listed.CreateReadOnlyList<int>(65, 66, 67)), Listed.CreateReadOnlyList<int>(1, 256, 65535), Listed.CreateReadOnlyList<bool>(false, true));
        shapeBytes = shape.Encode();
        console.Log("Shape " + shapeByteSize.ToString(CultureInfo.InvariantCulture) + ": " + Hex(shapeBytes));
        Shape shapeBack;
        try
        {
            shapeBack = Shape.Decode(shapeBytes, 0);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{(shapeBack.Closed ? "true" : "false")} {shapeBack.Id} {shapeBack.Origin.X},{shapeBack.Origin.Y} {Listed.Get(shapeBack.Corners, 1).Y} {Hex(shapeBack.Tag)} {Listed.Get(shapeBack.Weights, 2)} {(Listed.Get(shapeBack.Flags, 1) ? "true" : "false")}"));
        console.Log("again: " + (BytesSupport.Eq(shapeBack.Encode(), shapeBytes) ? "true" : "false"));
        Point point;
        try
        {
            point = Point.Decode(BytesOf(Listed.CreateReadOnlyList<int>(9, 9, 1, 0, 2, 0)), 2);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"point at 2: {point.X},{point.Y}"));
        console.Log("short: " + TryShape(BytesSupport.Slice(shapeBytes, 0, 29)));
        string t2;
        try
        {
            Point.Decode(intBytes, intBytes.Length);
            t2 = "decoded";
        }
        catch
        {
            t2 = "failed";
        }
        console.Log("at the end: " + t2);
        console.Log("bad Boolean: " + TryShape(Changed(0, 2)));
        console.Log("checked padding: " + TryShape(Changed(5, 1)));
        console.Log("checked trailing padding: " + TryShape(Changed(29, 1)));
        console.Log("unchecked padding: " + TryShape(Changed(1, 7)));
        byte[] longer = BytesOf(Listed.CreateReadOnlyList<int>(1, 2, 3, 4, 5));
        string t3;
        try
        {
            Point.DecodeExact(longer);
            t3 = "decoded";
        }
        catch
        {
            t3 = "failed";
        }
        console.Log("exact, extra byte: " + t3);
        Point t4;
        try
        {
            t4 = Point.Decode(longer, 0);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log("prefix of longer: " + t4.Y.ToString(CultureInfo.InvariantCulture));
        markerByteSize = 0;
        string @string = "no bytes, at the end: " + markerByteSize.ToString(CultureInfo.InvariantCulture) + " ";
        string t5;
        try
        {
            Marker.Decode(intBytes, intBytes.Length);
            t5 = "decoded";
        }
        catch
        {
            t5 = "failed";
        }
        console.Log(@string + t5);
        ihdrByteSize = 13;
        byte[] chunk = BytesOf(Listed.CreateReadOnlyList<int>(0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0));
        Ihdr ihdr;
        try
        {
            ihdr = Ihdr.DecodeExact(chunk);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"IHDR {ihdrByteSize}: {ihdr.Width} x {ihdr.Height}, depth {ihdr.BitDepth}, color type {ihdr.ColorType}, interlace {ihdr.InterlaceMethod}"));
        console.Log(Hex(ihdr.Encode()) + " " + (BytesSupport.Eq(ihdr.Encode(), IhdrByHand(ihdr)) ? "true" : "false") + " " + (BytesSupport.Eq(ihdr.Encode(), chunk) ? "true" : "false"));
        wasmPreambleByteSize = 8;
        wasmMagic = BytesOf(Listed.CreateReadOnlyList<int>(0, 97, 115, 109));
        byte[] module = BytesOf(Listed.CreateReadOnlyList<int>(0, 97, 115, 109, 1, 0, 0, 0, 1, 4));
        WasmPreamble preamble;
        try
        {
            preamble = WasmPreamble.Decode(module, 0);
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log("wasm " + (IsWasm(module) ? "true" : "false") + " " + (IsWasm(chunk) ? "true" : "false") + " version " + preamble.Version.ToString(CultureInfo.InvariantCulture));
        console.Log(Hex(new WasmPreamble(preamble.Magic, 1L).Encode()));
        afterByteSize = 2;
        beforeByteSize = 1 + afterByteSize;
        Before before = new Before(1, new After(2));
        Before beforeBack;
        try
        {
            beforeBack = Before.DecodeExact(before.Encode());
        }
        catch
        {
            Environment.FailFast("panic");
            throw new InvalidOperationException();
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"Before {beforeByteSize}: {Hex(before.Encode())} {beforeBack.After.N}"));
        paddedByteSize = 7;
        Padded padded = new Padded(Listed.CreateReadOnlyList<bool>(true, false));
        paddedBytes = padded.Encode();
        console.Log("Padded " + paddedByteSize.ToString(CultureInfo.InvariantCulture) + ": " + Hex(paddedBytes));
        console.Log("wide checked padding: " + PaddedChanged(2));
        console.Log("bad Boolean in a list: " + PaddedChanged(4));
        console.Log("unchecked trailing padding: " + PaddedChanged(6));
        Ihdr tooWide = new Ihdr(4294967296L, 78L, 8, 6, 0, 0, 0);
        console.Log("made " + tooWide.Width.ToString(CultureInfo.InvariantCulture));
    }
}

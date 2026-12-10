using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Wide
{
    private readonly long a;
    private readonly long b;
    private readonly double c;
    private readonly double d;
    private readonly IReadOnlyList<double> e;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.wideByteSize;
        }
    }

    public Wide(long a, long b, double c, double d, IReadOnlyList<double> e)
    {
        this.a = a;
        this.b = b;
        double rounded = Float64.RoundToFloat32(c);
        if (Float64.Compare(rounded, 3.4028234663852886e38) > 0 && Float64.Compare(c, rounded) < 0)
        {
            Environment.FailFast("value " + LayoutsGlobal.FormatFloat64(c) + " out of range for f32");
            throw new InvalidOperationException();
        }
        if (Float64.Compare(rounded, -3.4028234663852886e38) < 0 && Float64.Compare(c, rounded) > 0)
        {
            Environment.FailFast("value " + LayoutsGlobal.FormatFloat64(c) + " out of range for f32");
            throw new InvalidOperationException();
        }
        this.c = rounded;
        this.d = d;
        if (e.Count != 2)
        {
            Environment.FailFast("Wide.e needs length 2, not " + e.Count.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        {
            int length = e.Count;
            int i = 0;
            while (i < length)
            {
                double e2_2 = Listed.Get(e, i);
                i = i + 1;
                double rounded2 = Float64.RoundToFloat32(e2_2);
                if (Float64.Compare(rounded2, 3.4028234663852886e38) > 0 && Float64.Compare(e2_2, rounded2) < 0)
                {
                    Environment.FailFast("value " + LayoutsGlobal.FormatFloat64(e2_2) + " out of range for f32");
                    throw new InvalidOperationException();
                }
                if (Float64.Compare(rounded2, -3.4028234663852886e38) < 0 && Float64.Compare(e2_2, rounded2) > 0)
                {
                    Environment.FailFast("value " + LayoutsGlobal.FormatFloat64(e2_2) + " out of range for f32");
                    throw new InvalidOperationException();
                }
            }
        }
        this.e = Listed.Map(e, (double e2) => Float64.RoundToFloat32(e2));
    }

    public long A
    {
        get
        {
            return this.a;
        }
    }

    public long B
    {
        get
        {
            return this.b;
        }
    }

    public double C
    {
        get
        {
            return this.c;
        }
    }

    public double D
    {
        get
        {
            return this.d;
        }
    }

    public IReadOnlyList<double> E
    {
        get
        {
            return this.e;
        }
    }

    public static void EncodeTo(Wide value, BytesBuilder @out)
    {
        BytesSupport.AppendI64Le(@out, value.a);
        BytesSupport.AppendI64Le(@out, value.b);
        BytesSupport.AppendF32Le(@out, value.c);
        BytesSupport.AppendF64Be(@out, value.d);
        {
            IReadOnlyList<double> list = value.e;
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                double e2 = Listed.Get(list, i);
                i = i + 1;
                BytesSupport.AppendF32Be(@out, e2);
            }
        }
    }

    public static Wide Decode(byte[] bytes, int offset)
    {
        if (offset < 0)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 36)
        {
            Truncated();
        }
        long a2 = BytesSupport.GetI64Le(bytes, offset);
        long b2 = BytesSupport.GetI64Le(bytes, offset + 8);
        double c2 = BytesSupport.GetF32Le(bytes, offset + 16);
        double d2 = BytesSupport.GetF64Be(bytes, offset + 20);
        IList<double> eBuilder = new List<double>();
        {
            int i2 = 0;
            while (i2 < 2)
            {
                double item = BytesSupport.GetF32Be(bytes, offset + 28 + i2 * 4);
                eBuilder.Add(item);
                i2 = i2 + 1;
            }
        }
        IReadOnlyList<double> e2 = Listed.ToReadOnlyList(eBuilder);
        return new Wide(a2, b2, c2, d2, e2);
    }

    public static Wide DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 36)
        {
            ExtraBytes();
        }
        return Decode(bytes, 0);
    }

    public byte[] Encode()
    {
        BytesBuilder @out = BytesSupport.NewBuilder();
        EncodeTo(this, @out);
        return BytesSupport.ToBytes(@out);
    }

    internal static void Truncated()
    {
        Core.Bubble();
    }

    internal static void ExtraBytes()
    {
        Core.Bubble();
    }
}

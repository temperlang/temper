using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Point
{
    private readonly int x;
    private readonly int y;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.pointByteSize;
        }
    }

    public Point(int x, int y)
    {
        if (x < -32768 || x > 32767)
        {
            Environment.FailFast("value " + x.ToString(CultureInfo.InvariantCulture) + " out of range for i16");
            throw new InvalidOperationException();
        }
        this.x = x;
        if (y < -32768 || y > 32767)
        {
            Environment.FailFast("value " + y.ToString(CultureInfo.InvariantCulture) + " out of range for i16");
            throw new InvalidOperationException();
        }
        this.y = y;
    }

    public int X
    {
        get
        {
            return this.x;
        }
    }

    public int Y
    {
        get
        {
            return this.y;
        }
    }

    public static void EncodeTo(Point value, BytesBuilder @out)
    {
        BytesSupport.AppendI16Le(@out, value.x);
        BytesSupport.AppendI16Le(@out, value.y);
    }

    public static Point Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 4)
        {
            Truncated();
        }
        int x2 = BytesSupport.GetI16Le(bytes, offset);
        int y2 = BytesSupport.GetI16Le(bytes, offset + 2);
        return new Point(x2, y2);
    }

    public static Point DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 4)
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

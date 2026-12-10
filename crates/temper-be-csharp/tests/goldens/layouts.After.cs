using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class After
{
    private readonly int n;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.afterByteSize;
        }
    }

    public After(int n)
    {
        if (n < 0 || n > 65535)
        {
            Environment.FailFast("value " + n.ToString(CultureInfo.InvariantCulture) + " out of range for u16");
            throw new InvalidOperationException();
        }
        this.n = n;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }

    public static void EncodeTo(After value, BytesBuilder @out)
    {
        BytesSupport.AppendU16Be(@out, value.n);
    }

    public static After Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 2)
        {
            Truncated();
        }
        int n2 = BytesSupport.GetU16Be(bytes, offset);
        return new After(n2);
    }

    public static After DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 2)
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

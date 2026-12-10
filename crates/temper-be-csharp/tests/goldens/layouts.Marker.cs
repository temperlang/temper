using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Marker
{
    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.markerByteSize;
        }
    }

    public Marker()
    {
    }

    public static void EncodeTo(Marker value, BytesBuilder @out)
    {
    }

    public static Marker Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 0)
        {
            Truncated();
        }
        return new Marker();
    }

    public static Marker DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 0)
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

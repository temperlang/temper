using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Before
{
    private readonly int tag;
    private readonly After after;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.beforeByteSize;
        }
    }

    public Before(int tag, After after)
    {
        if (tag < 0 || tag > 255)
        {
            Environment.FailFast("value " + tag.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.tag = tag;
        this.after = after;
    }

    public int Tag
    {
        get
        {
            return this.tag;
        }
    }

    public After After
    {
        get
        {
            return this.after;
        }
    }

    public static void EncodeTo(Before value, BytesBuilder @out)
    {
        BytesSupport.AppendU8(@out, value.tag);
        After.EncodeTo(value.after, @out);
    }

    public static Before Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < Before.ByteSize)
        {
            Truncated();
        }
        int tag2 = BytesSupport.Get(bytes, offset);
        After after2 = After.Decode(bytes, offset + 1);
        return new Before(tag2, after2);
    }

    public static Before DecodeExact(byte[] bytes)
    {
        if (bytes.Length > Before.ByteSize)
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

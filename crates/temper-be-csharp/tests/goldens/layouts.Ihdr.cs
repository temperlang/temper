using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Ihdr
{
    private readonly long width;
    private readonly long height;
    private readonly int bitDepth;
    private readonly int colorType;
    private readonly int compressionMethod;
    private readonly int filterMethod;
    private readonly int interlaceMethod;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.ihdrByteSize;
        }
    }

    public Ihdr(long width, long height, int bitDepth, int colorType, int compressionMethod, int filterMethod, int interlaceMethod)
    {
        if (width < 0L || width > 4294967295L)
        {
            Environment.FailFast("value " + width.ToString(CultureInfo.InvariantCulture) + " out of range for u32");
            throw new InvalidOperationException();
        }
        this.width = width;
        if (height < 0L || height > 4294967295L)
        {
            Environment.FailFast("value " + height.ToString(CultureInfo.InvariantCulture) + " out of range for u32");
            throw new InvalidOperationException();
        }
        this.height = height;
        if (bitDepth < 0 || bitDepth > 255)
        {
            Environment.FailFast("value " + bitDepth.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.bitDepth = bitDepth;
        if (colorType < 0 || colorType > 255)
        {
            Environment.FailFast("value " + colorType.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.colorType = colorType;
        if (compressionMethod < 0 || compressionMethod > 255)
        {
            Environment.FailFast("value " + compressionMethod.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.compressionMethod = compressionMethod;
        if (filterMethod < 0 || filterMethod > 255)
        {
            Environment.FailFast("value " + filterMethod.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.filterMethod = filterMethod;
        if (interlaceMethod < 0 || interlaceMethod > 255)
        {
            Environment.FailFast("value " + interlaceMethod.ToString(CultureInfo.InvariantCulture) + " out of range for u8");
            throw new InvalidOperationException();
        }
        this.interlaceMethod = interlaceMethod;
    }

    public long Width
    {
        get
        {
            return this.width;
        }
    }

    public long Height
    {
        get
        {
            return this.height;
        }
    }

    public int BitDepth
    {
        get
        {
            return this.bitDepth;
        }
    }

    public int ColorType
    {
        get
        {
            return this.colorType;
        }
    }

    public int CompressionMethod
    {
        get
        {
            return this.compressionMethod;
        }
    }

    public int FilterMethod
    {
        get
        {
            return this.filterMethod;
        }
    }

    public int InterlaceMethod
    {
        get
        {
            return this.interlaceMethod;
        }
    }

    public static void EncodeTo(Ihdr value, BytesBuilder @out)
    {
        BytesSupport.AppendU32Be(@out, value.width);
        BytesSupport.AppendU32Be(@out, value.height);
        BytesSupport.AppendU8(@out, value.bitDepth);
        BytesSupport.AppendU8(@out, value.colorType);
        BytesSupport.AppendU8(@out, value.compressionMethod);
        BytesSupport.AppendU8(@out, value.filterMethod);
        BytesSupport.AppendU8(@out, value.interlaceMethod);
    }

    public static Ihdr Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 13)
        {
            Truncated();
        }
        long width2 = BytesSupport.GetU32Be(bytes, offset);
        long height2 = BytesSupport.GetU32Be(bytes, offset + 4);
        int bitDepth2 = BytesSupport.Get(bytes, offset + 8);
        int colorType2 = BytesSupport.Get(bytes, offset + 9);
        int compressionMethod2 = BytesSupport.Get(bytes, offset + 10);
        int filterMethod2 = BytesSupport.Get(bytes, offset + 11);
        int interlaceMethod2 = BytesSupport.Get(bytes, offset + 12);
        return new Ihdr(width2, height2, bitDepth2, colorType2, compressionMethod2, filterMethod2, interlaceMethod2);
    }

    public static Ihdr DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 13)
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

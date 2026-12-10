using System;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class WasmPreamble
{
    private readonly byte[] magic;
    private readonly long version;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.wasmPreambleByteSize;
        }
    }

    public WasmPreamble(byte[] magic, long version)
    {
        if (magic.Length != 4)
        {
            Environment.FailFast("WasmPreamble.magic needs length 4, not " + magic.Length.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        this.magic = magic;
        if (version < 0L || version > 4294967295L)
        {
            Environment.FailFast("value " + version.ToString(CultureInfo.InvariantCulture) + " out of range for u32");
            throw new InvalidOperationException();
        }
        this.version = version;
    }

    public byte[] Magic
    {
        get
        {
            return this.magic;
        }
    }

    public long Version
    {
        get
        {
            return this.version;
        }
    }

    public static void EncodeTo(WasmPreamble value, BytesBuilder @out)
    {
        BytesSupport.Append(@out, value.magic);
        BytesSupport.AppendU32Le(@out, value.version);
    }

    public static WasmPreamble Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < 8)
        {
            Truncated();
        }
        byte[] magic2 = BytesSupport.Slice(bytes, offset, offset + 4);
        long version2 = BytesSupport.GetU32Le(bytes, offset + 4);
        return new WasmPreamble(magic2, version2);
    }

    public static WasmPreamble DecodeExact(byte[] bytes)
    {
        if (bytes.Length > 8)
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

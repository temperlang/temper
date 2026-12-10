using System;
using System.Buffers.Binary;
using System.Collections.Generic;
using System.Globalization;
using System.Text;

namespace TemperLang.Core
{
    public sealed class BytesBuilder
    {
        private byte[] bytes = new byte[16];
        private int length;

        public int Length => length;

        public void Append(ReadOnlySpan<byte> more) => more.CopyTo(Reserve(more.Length));

        public byte[] ToArray() => bytes.AsSpan(0, length).ToArray();

        internal Span<byte> Reserve(int size)
        {
            int at = length;
            int need = at + size;
            if (need > bytes.Length)
            {
                Array.Resize(ref bytes, Math.Max(need, bytes.Length * 2));
            }
            length = need;
            return bytes.AsSpan(at, size);
        }

        internal Span<byte> At(int offset, int size)
        {
            BytesSupport.CheckSpan(length, offset, size);
            return bytes.AsSpan(offset, size);
        }
    }

    public static class BytesSupport
    {
        private static readonly UTF8Encoding Strict = new UTF8Encoding(false, true);
        private static readonly UTF8Encoding Lossy = new UTF8Encoding(false, false);

        internal static void CheckSpan(int length, int offset, int size)
        {
            if (offset < 0)
            {
                Core.IndexOutOfBounds(offset, length);
            }
            if (offset > length - size)
            {
                Core.IndexOutOfBounds(Math.Max(offset, length), length);
            }
        }

        private static long Checked(long value, long low, long high, string width)
        {
            if (value < low || value > high)
            {
                Environment.FailFast(
                    "value " + value.ToString(CultureInfo.InvariantCulture) + " out of range for " + width
                );
            }
            return value;
        }

        public static byte[] Copy(byte[] b)
        {
            return (byte[])b.Clone();
        }

        private static ReadOnlySpan<byte> Read(byte[] b, int offset, int size)
        {
            CheckSpan(b.Length, offset, size);
            return b.AsSpan(offset, size);
        }

        public static int Length(byte[] b) => b.Length;

        public static string FromValidUtf8(byte[] b, int begin, int end) =>
            Lossy.GetString(b, begin, end - begin);

        public static int Get(byte[] b, int index) => Read(b, index, 1)[0];

        public static int GetI8(byte[] b, int offset) => (sbyte)Read(b, offset, 1)[0];

        public static int GetU16Be(byte[] b, int offset) =>
            BinaryPrimitives.ReadUInt16BigEndian(Read(b, offset, 2));

        public static int GetU16Le(byte[] b, int offset) =>
            BinaryPrimitives.ReadUInt16LittleEndian(Read(b, offset, 2));

        public static int GetI16Be(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt16BigEndian(Read(b, offset, 2));

        public static int GetI16Le(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt16LittleEndian(Read(b, offset, 2));

        public static int GetI32Be(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt32BigEndian(Read(b, offset, 4));

        public static int GetI32Le(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt32LittleEndian(Read(b, offset, 4));

        public static long GetU32Be(byte[] b, int offset) =>
            BinaryPrimitives.ReadUInt32BigEndian(Read(b, offset, 4));

        public static long GetU32Le(byte[] b, int offset) =>
            BinaryPrimitives.ReadUInt32LittleEndian(Read(b, offset, 4));

        public static long GetI64Be(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt64BigEndian(Read(b, offset, 8));

        public static long GetI64Le(byte[] b, int offset) =>
            BinaryPrimitives.ReadInt64LittleEndian(Read(b, offset, 8));

        public static double GetF32Be(byte[] b, int offset) =>
            Float64.FromFloat32Bits(BinaryPrimitives.ReadInt32BigEndian(Read(b, offset, 4)));

        public static double GetF32Le(byte[] b, int offset) =>
            Float64.FromFloat32Bits(BinaryPrimitives.ReadInt32LittleEndian(Read(b, offset, 4)));

        public static double GetF64Be(byte[] b, int offset) =>
            BitConverter.Int64BitsToDouble(BinaryPrimitives.ReadInt64BigEndian(Read(b, offset, 8)));

        public static double GetF64Le(byte[] b, int offset) =>
            BitConverter.Int64BitsToDouble(BinaryPrimitives.ReadInt64LittleEndian(Read(b, offset, 8)));

        public static byte[] Slice(byte[] b, int begin, int end)
        {
            int length = b.Length;
            begin = Math.Min(Math.Max(begin, 0), length);
            end = Math.Max(begin, Math.Min(Math.Max(end, 0), length));
            return b.AsSpan(begin, end - begin).ToArray();
        }

        public static byte[] Concat(IReadOnlyList<byte[]> parts)
        {
            int total = 0;
            foreach (byte[] part in parts)
            {
                total += part.Length;
            }
            byte[] output = new byte[total];
            int at = 0;
            foreach (byte[] part in parts)
            {
                part.CopyTo(output, at);
                at += part.Length;
            }
            return output;
        }

        public static bool Eq(byte[] a, byte[] b) => a.AsSpan().SequenceEqual(b);

        public static BytesBuilder NewBuilder() => new BytesBuilder();

        public static void Append(BytesBuilder bb, byte[] b) => bb.Append(b);

        public static void AppendUtf8(BytesBuilder bb, string s) => bb.Append(ToUtf8(s));

        public static byte[] ToBytes(BytesBuilder bb) => bb.ToArray();

        public static void AppendU8(BytesBuilder bb, int value) =>
            bb.Reserve(1)[0] = (byte)Checked(value, 0, 0xFF, "u8");

        public static void AppendI8(BytesBuilder bb, int value) =>
            bb.Reserve(1)[0] = (byte)Checked(value, -0x80, 0x7F, "i8");

        public static void AppendU16Be(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteUInt16BigEndian(bb.Reserve(2), (ushort)Checked(value, 0, 0xFFFF, "u16"));

        public static void AppendU16Le(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteUInt16LittleEndian(bb.Reserve(2), (ushort)Checked(value, 0, 0xFFFF, "u16"));

        public static void AppendI16Be(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteInt16BigEndian(bb.Reserve(2), (short)Checked(value, -0x8000, 0x7FFF, "i16"));

        public static void AppendI16Le(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteInt16LittleEndian(bb.Reserve(2), (short)Checked(value, -0x8000, 0x7FFF, "i16"));

        public static void AppendI32Be(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteInt32BigEndian(bb.Reserve(4), value);

        public static void AppendI32Le(BytesBuilder bb, int value) =>
            BinaryPrimitives.WriteInt32LittleEndian(bb.Reserve(4), value);

        public static void AppendU32Be(BytesBuilder bb, long value) =>
            BinaryPrimitives.WriteUInt32BigEndian(bb.Reserve(4), (uint)Checked(value, 0, 0xFFFF_FFFF, "u32"));

        public static void AppendU32Le(BytesBuilder bb, long value) =>
            BinaryPrimitives.WriteUInt32LittleEndian(bb.Reserve(4), (uint)Checked(value, 0, 0xFFFF_FFFF, "u32"));

        public static void AppendI64Be(BytesBuilder bb, long value) =>
            BinaryPrimitives.WriteInt64BigEndian(bb.Reserve(8), value);

        public static void AppendI64Le(BytesBuilder bb, long value) =>
            BinaryPrimitives.WriteInt64LittleEndian(bb.Reserve(8), value);

        public static void AppendF32Be(BytesBuilder bb, double value) =>
            BinaryPrimitives.WriteInt32BigEndian(bb.Reserve(4), Float64.ToFloat32Bits(value));

        public static void AppendF32Le(BytesBuilder bb, double value) =>
            BinaryPrimitives.WriteInt32LittleEndian(bb.Reserve(4), Float64.ToFloat32Bits(value));

        public static void AppendF64Be(BytesBuilder bb, double value) =>
            BinaryPrimitives.WriteInt64BigEndian(bb.Reserve(8), Float64.ToBits(value));

        public static void AppendF64Le(BytesBuilder bb, double value) =>
            BinaryPrimitives.WriteInt64LittleEndian(bb.Reserve(8), Float64.ToBits(value));

        public static void SetU8(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 1);
            at[0] = (byte)Checked(value, 0, 0xFF, "u8");
        }

        public static void SetI8(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 1);
            at[0] = (byte)Checked(value, -0x80, 0x7F, "i8");
        }

        public static void SetU16Be(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 2);
            BinaryPrimitives.WriteUInt16BigEndian(at, (ushort)Checked(value, 0, 0xFFFF, "u16"));
        }

        public static void SetU16Le(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 2);
            BinaryPrimitives.WriteUInt16LittleEndian(at, (ushort)Checked(value, 0, 0xFFFF, "u16"));
        }

        public static void SetI16Be(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 2);
            BinaryPrimitives.WriteInt16BigEndian(at, (short)Checked(value, -0x8000, 0x7FFF, "i16"));
        }

        public static void SetI16Le(BytesBuilder bb, int offset, int value)
        {
            Span<byte> at = bb.At(offset, 2);
            BinaryPrimitives.WriteInt16LittleEndian(at, (short)Checked(value, -0x8000, 0x7FFF, "i16"));
        }

        public static void SetI32Be(BytesBuilder bb, int offset, int value) =>
            BinaryPrimitives.WriteInt32BigEndian(bb.At(offset, 4), value);

        public static void SetI32Le(BytesBuilder bb, int offset, int value) =>
            BinaryPrimitives.WriteInt32LittleEndian(bb.At(offset, 4), value);

        public static void SetU32Be(BytesBuilder bb, int offset, long value)
        {
            Span<byte> at = bb.At(offset, 4);
            BinaryPrimitives.WriteUInt32BigEndian(at, (uint)Checked(value, 0, 0xFFFF_FFFF, "u32"));
        }

        public static void SetU32Le(BytesBuilder bb, int offset, long value)
        {
            Span<byte> at = bb.At(offset, 4);
            BinaryPrimitives.WriteUInt32LittleEndian(at, (uint)Checked(value, 0, 0xFFFF_FFFF, "u32"));
        }

        public static void SetI64Be(BytesBuilder bb, int offset, long value) =>
            BinaryPrimitives.WriteInt64BigEndian(bb.At(offset, 8), value);

        public static void SetI64Le(BytesBuilder bb, int offset, long value) =>
            BinaryPrimitives.WriteInt64LittleEndian(bb.At(offset, 8), value);

        public static void SetF32Be(BytesBuilder bb, int offset, double value) =>
            BinaryPrimitives.WriteInt32BigEndian(bb.At(offset, 4), Float64.ToFloat32Bits(value));

        public static void SetF32Le(BytesBuilder bb, int offset, double value) =>
            BinaryPrimitives.WriteInt32LittleEndian(bb.At(offset, 4), Float64.ToFloat32Bits(value));

        public static void SetF64Be(BytesBuilder bb, int offset, double value) =>
            BinaryPrimitives.WriteInt64BigEndian(bb.At(offset, 8), Float64.ToBits(value));

        public static void SetF64Le(BytesBuilder bb, int offset, double value) =>
            BinaryPrimitives.WriteInt64LittleEndian(bb.At(offset, 8), Float64.ToBits(value));

        public static byte[] ToUtf8(string s) => Lossy.GetBytes(s);

        public static string FromUtf8(byte[] b)
        {
            try
            {
                return Strict.GetString(b);
            }
            catch (DecoderFallbackException)
            {
                return Core.Bubble<string>();
            }
        }

        public static string FromUtf8Lossy(byte[] b) => Lossy.GetString(b);
    }
}

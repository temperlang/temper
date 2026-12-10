using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Layouts;

internal class Shape
{
    private readonly bool closed;
    private readonly int id;
    private readonly Point origin;
    private readonly IReadOnlyList<Point> corners;
    private readonly byte[] tag;
    private readonly IReadOnlyList<int> weights;
    private readonly IReadOnlyList<bool> flags;

    public static int ByteSize
    {
        get
        {
            return LayoutsGlobal.shapeByteSize;
        }
    }

    public Shape(bool closed, int id, Point origin, IReadOnlyList<Point> corners, byte[] tag, IReadOnlyList<int> weights, IReadOnlyList<bool> flags)
    {
        this.closed = closed;
        if (id < 0 || id > 65535)
        {
            Environment.FailFast("value " + id.ToString(CultureInfo.InvariantCulture) + " out of range for u16");
            throw new InvalidOperationException();
        }
        this.id = id;
        this.origin = origin;
        if (corners.Count != 2)
        {
            Environment.FailFast("Shape.corners needs length 2, not " + corners.Count.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        this.corners = corners;
        if (tag.Length != 3)
        {
            Environment.FailFast("Shape.tag needs length 3, not " + tag.Length.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        this.tag = tag;
        if (weights.Count != 3)
        {
            Environment.FailFast("Shape.weights needs length 3, not " + weights.Count.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        {
            int length = weights.Count;
            int i = 0;
            while (i < length)
            {
                int e2 = Listed.Get(weights, i);
                i = i + 1;
                if (e2 < 0 || e2 > 65535)
                {
                    Environment.FailFast("value " + e2.ToString(CultureInfo.InvariantCulture) + " out of range for u16");
                    throw new InvalidOperationException();
                }
            }
        }
        this.weights = weights;
        if (flags.Count != 2)
        {
            Environment.FailFast("Shape.flags needs length 2, not " + flags.Count.ToString(CultureInfo.InvariantCulture));
            throw new InvalidOperationException();
        }
        this.flags = flags;
    }

    public bool Closed
    {
        get
        {
            return this.closed;
        }
    }

    public int Id
    {
        get
        {
            return this.id;
        }
    }

    public Point Origin
    {
        get
        {
            return this.origin;
        }
    }

    public IReadOnlyList<Point> Corners
    {
        get
        {
            return this.corners;
        }
    }

    public byte[] Tag
    {
        get
        {
            return this.tag;
        }
    }

    public IReadOnlyList<int> Weights
    {
        get
        {
            return this.weights;
        }
    }

    public IReadOnlyList<bool> Flags
    {
        get
        {
            return this.flags;
        }
    }

    public static void EncodeTo(Shape value, BytesBuilder @out)
    {
        BytesSupport.AppendU8(@out, value.closed ? 1 : 0);
        {
            int i = 0;
            while (i < 2)
            {
                BytesSupport.AppendU8(@out, 0);
                i = i + 1;
            }
        }
        BytesSupport.AppendU16Be(@out, value.id);
        BytesSupport.AppendU8(@out, 0);
        Point.EncodeTo(value.origin, @out);
        {
            IReadOnlyList<Point> list = value.corners;
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                Point e = Listed.Get(list, i);
                i = i + 1;
                Point.EncodeTo(e, @out);
            }
        }
        BytesSupport.Append(@out, value.tag);
        {
            IReadOnlyList<int> list = value.weights;
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                int e2 = Listed.Get(list, i);
                i = i + 1;
                BytesSupport.AppendU16Le(@out, e2);
            }
        }
        {
            IReadOnlyList<bool> list = value.flags;
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                bool e3 = Listed.Get(list, i);
                i = i + 1;
                BytesSupport.AppendU8(@out, e3 ? 1 : 0);
            }
        }
        BytesSupport.AppendU8(@out, 0);
    }

    public static Shape Decode(byte[] bytes, int offset)
    {
        if (offset < 0 || offset > bytes.Length)
        {
            Environment.FailFast(string.Create(CultureInfo.InvariantCulture, $"index {offset} out of bounds for length {bytes.Length}"));
            throw new InvalidOperationException();
        }
        if (bytes.Length - offset < Shape.ByteSize)
        {
            Truncated();
        }
        int @byte = BytesSupport.Get(bytes, offset);
        if (@byte > 1)
        {
            BadBoolean();
        }
        bool closed2 = @byte == 1;
        int id2 = BytesSupport.GetU16Be(bytes, offset + 3);
        if (BytesSupport.Get(bytes, offset + 5) != 0)
        {
            BadPadding();
        }
        Point origin2 = Point.Decode(bytes, offset + 6);
        IList<Point> cornersBuilder = new List<Point>();
        {
            int i2 = 0;
            while (i2 < 2)
            {
                Point item = Point.Decode(bytes, offset + 6 + Point.ByteSize + i2 * Point.ByteSize);
                cornersBuilder.Add(item);
                i2 = i2 + 1;
            }
        }
        IReadOnlyList<Point> corners2 = Listed.ToReadOnlyList(cornersBuilder);
        byte[] tag2 = BytesSupport.Slice(bytes, offset + 6 + Point.ByteSize * 3, offset + 6 + Point.ByteSize * 3 + 3);
        IList<int> weightsBuilder = new List<int>();
        {
            int i3 = 0;
            while (i3 < 3)
            {
                int item2 = BytesSupport.GetU16Le(bytes, offset + 9 + Point.ByteSize * 3 + i3 * 2);
                weightsBuilder.Add(item2);
                i3 = i3 + 1;
            }
        }
        IReadOnlyList<int> weights2 = Listed.ToReadOnlyList(weightsBuilder);
        IList<bool> flagsBuilder = new List<bool>();
        {
            int i4 = 0;
            while (i4 < 2)
            {
                int byte2 = BytesSupport.Get(bytes, offset + 15 + Point.ByteSize * 3 + i4 * 1);
                if (byte2 > 1)
                {
                    BadBoolean();
                }
                bool item3 = byte2 == 1;
                flagsBuilder.Add(item3);
                i4 = i4 + 1;
            }
        }
        IReadOnlyList<bool> flags2 = Listed.ToReadOnlyList(flagsBuilder);
        if (BytesSupport.Get(bytes, offset + 17 + Point.ByteSize * 3) != 0)
        {
            BadPadding();
        }
        return new Shape(closed2, id2, origin2, corners2, tag2, weights2, flags2);
    }

    public static Shape DecodeExact(byte[] bytes)
    {
        if (bytes.Length > Shape.ByteSize)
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

    internal static void BadBoolean()
    {
        Core.Bubble();
    }

    internal static void BadPadding()
    {
        Core.Bubble();
    }
}

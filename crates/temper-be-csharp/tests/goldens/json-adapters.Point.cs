using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Point
{
    private readonly int x;
    private readonly int y;

    public Point(int x, int y)
    {
        this.x = x;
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

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("x");
        p.Int32_Value(this.x);
        p.ObjectKey("y");
        p.Int32_Value(this.y);
        p.EndObject();
    }

    public static Point? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        JsonObject obj;
        JsonObject? subject = d.ExpectObject(t);
        if (subject == null)
        {
            return null;
        }
        else
        {
            obj = subject;
        }
        int x;
        int? subject2 = Optional.ToNullable<int>(d.DecodeProperty(obj, "x", JsonGlobal.Int32_JsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            x = subject2.Value;
        }
        int y;
        int? subject3 = Optional.ToNullable<int>(d.DecodeProperty(obj, "y", JsonGlobal.Int32_JsonAdapter()));
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            y = subject3.Value;
        }
        return new Point(x, y);
    }

    public static IJsonAdapter<Point> JsonAdapter()
    {
        return new PointJsonAdapter();
    }
}

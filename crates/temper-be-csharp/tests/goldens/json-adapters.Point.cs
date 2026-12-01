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

    public static Point? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        JsonObject obj;
        if (t is JsonObject)
        {
            obj = (JsonObject)t;
        }
        else
        {
            return null;
        }
        IJsonSyntaxTree xTree;
        IJsonSyntaxTree? subject = obj.PropertyValueOrNull("x");
        if (subject == null)
        {
            return null;
        }
        else
        {
            xTree = subject;
        }
        IJsonNumeric xJson;
        if (xTree is IJsonNumeric)
        {
            xJson = (IJsonNumeric)xTree;
        }
        else
        {
            return null;
        }
        int x;
        int? subject2 = xJson.AsInt32();
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            x = subject2.Value;
        }
        IJsonSyntaxTree yTree;
        IJsonSyntaxTree? subject3 = obj.PropertyValueOrNull("y");
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            yTree = subject3;
        }
        IJsonNumeric yJson;
        if (yTree is IJsonNumeric)
        {
            yJson = (IJsonNumeric)yTree;
        }
        else
        {
            return null;
        }
        int y;
        int? subject4 = yJson.AsInt32();
        if (subject4 == null)
        {
            return null;
        }
        else
        {
            y = subject4.Value;
        }
        return new Point(x, y);
    }

    public static IJsonAdapter<Point> JsonAdapter()
    {
        return new PointJsonAdapter();
    }
}

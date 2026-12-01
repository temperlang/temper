using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Circle : IShape
{
    private readonly int radius;

    public Circle(int radius)
    {
        this.radius = radius;
    }

    public int Radius
    {
        get
        {
            return this.radius;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("radius");
        p.Int32_Value(this.radius);
        p.EndObject();
    }

    public static Circle? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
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
        IJsonSyntaxTree radiusTree;
        IJsonSyntaxTree? subject = obj.PropertyValueOrNull("radius");
        if (subject == null)
        {
            return null;
        }
        else
        {
            radiusTree = subject;
        }
        IJsonNumeric radiusJson;
        if (radiusTree is IJsonNumeric)
        {
            radiusJson = (IJsonNumeric)radiusTree;
        }
        else
        {
            return null;
        }
        int radius;
        int? subject2 = radiusJson.AsInt32();
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            radius = subject2.Value;
        }
        return new Circle(radius);
    }

    public static IJsonAdapter<Circle> JsonAdapter()
    {
        return new CircleJsonAdapter();
    }
}

using TemperLang.Core;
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

    public static Circle? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
        int radius;
        int? subject2 = Optional.ToNullable<int>(d.DecodeProperty(obj, "radius", JsonGlobal.Int32_JsonAdapter()));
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

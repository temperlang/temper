using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IShape
{
    void EncodeToJson(IJsonProducer p);

    public static IShape DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        {
            JsonObject obj = d.ExpectObject(t);
            IJsonSyntaxTree? valueForRadius = obj.PropertyValueOrNull("radius");
            {
                if (valueForRadius != null)
                {
                    return Circle.JsonAdapter().DecodeFromJson(obj, d);
                }
                if (valueForRadius == null)
                {
                    return Rect.JsonAdapter().DecodeFromJson(obj, d);
                }
            }
            return d.Fail(Circle.JsonAdapter().DecodeFromJson(obj, d));
        }
    }

    public static IJsonAdapter<IShape> JsonAdapter()
    {
        return new ShapeJsonAdapter();
    }
}

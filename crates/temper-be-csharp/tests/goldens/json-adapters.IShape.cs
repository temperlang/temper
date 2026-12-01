using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IShape
{
    void EncodeToJson(IJsonProducer p);

    public static IShape? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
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
            IJsonSyntaxTree? valueForRadius = obj.PropertyValueOrNull("radius");
            {
                if (valueForRadius != null)
                {
                    return Optional.OrNull<Circle>(Circle.JsonAdapter().DecodeFromJson(obj, d));
                }
                if (valueForRadius == null)
                {
                    return Optional.OrNull<Rect>(Rect.JsonAdapter().DecodeFromJson(obj, d));
                }
            }
            d.Failed = true;
            return null;
        }
    }

    public static IJsonAdapter<IShape> JsonAdapter()
    {
        return new ShapeJsonAdapter();
    }
}

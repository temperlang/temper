using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IShape
{
    void EncodeToJson(IJsonProducer p);

    public static IShape? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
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
            IJsonSyntaxTree? valueForRadius = obj.PropertyValueOrNull("radius");
            {
                if (valueForRadius != null)
                {
                    return Optional.OrNull<Circle>(Circle.JsonAdapter().DecodeFromJson(obj, ic));
                }
                if (valueForRadius == null)
                {
                    return Optional.OrNull<Rect>(Rect.JsonAdapter().DecodeFromJson(obj, ic));
                }
            }
            return null;
        }
    }

    public static IJsonAdapter<IShape> JsonAdapter()
    {
        return new ShapeJsonAdapter();
    }
}

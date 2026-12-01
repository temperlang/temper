using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface ITree
{
    void EncodeToJson(IJsonProducer p);

    public static ITree? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
            IJsonSyntaxTree? valueForLeft = obj.PropertyValueOrNull("left");
            {
                if (valueForLeft != null)
                {
                    return Optional.OrNull<Branch>(Branch.JsonAdapter().DecodeFromJson(obj, d));
                }
                if (valueForLeft == null)
                {
                    return Optional.OrNull<Leaf>(Leaf.JsonAdapter().DecodeFromJson(obj, d));
                }
            }
            d.Failed = true;
            return null;
        }
    }

    public static IJsonAdapter<ITree> JsonAdapter()
    {
        return new TreeJsonAdapter();
    }
}

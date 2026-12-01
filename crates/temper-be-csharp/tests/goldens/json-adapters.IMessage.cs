using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IMessage
{
    void EncodeToJson(IJsonProducer p);

    public static IMessage? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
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
            IJsonSyntaxTree? valueForKind = obj.PropertyValueOrNull("kind");
            {
                if (valueForKind != null && valueForKind is JsonString)
                {
                    string subject = ((JsonString)valueForKind).Content;
                    if (subject == "hello")
                    {
                        return Optional.OrNull<Hello>(Hello.JsonAdapter().DecodeFromJson(obj, ic));
                    }
                    else if (subject == "bye")
                    {
                        return Optional.OrNull<Bye>(Bye.JsonAdapter().DecodeFromJson(obj, ic));
                    }
                }
            }
            return null;
        }
    }

    public static IJsonAdapter<IMessage> JsonAdapter()
    {
        return new MessageJsonAdapter();
    }
}

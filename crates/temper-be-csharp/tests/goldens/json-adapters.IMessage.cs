using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IMessage
{
    void EncodeToJson(IJsonProducer p);

    public static IMessage? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
            IJsonSyntaxTree? valueForKind = obj.PropertyValueOrNull("kind");
            {
                if (valueForKind != null && valueForKind is JsonString)
                {
                    string subject2 = ((JsonString)valueForKind).Content;
                    if (subject2 == "hello")
                    {
                        return Optional.OrNull<Hello>(Hello.JsonAdapter().DecodeFromJson(obj, d));
                    }
                    else if (subject2 == "bye")
                    {
                        return Optional.OrNull<Bye>(Bye.JsonAdapter().DecodeFromJson(obj, d));
                    }
                }
            }
            d.Failed = true;
            return null;
        }
    }

    public static IJsonAdapter<IMessage> JsonAdapter()
    {
        return new MessageJsonAdapter();
    }
}

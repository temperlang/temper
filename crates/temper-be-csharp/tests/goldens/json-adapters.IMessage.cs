using TemperLang.Std.Json;

namespace JsonAdapters;

internal interface IMessage
{
    void EncodeToJson(IJsonProducer p);

    public static IMessage DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        {
            JsonObject obj = d.ExpectObject(t);
            IJsonSyntaxTree? valueForKind = obj.PropertyValueOrNull("kind");
            {
                if (valueForKind != null && valueForKind is JsonString)
                {
                    string subject = ((JsonString)valueForKind).Content;
                    if (subject == "hello")
                    {
                        return Hello.JsonAdapter().DecodeFromJson(obj, d);
                    }
                    else if (subject == "bye")
                    {
                        return Bye.JsonAdapter().DecodeFromJson(obj, d);
                    }
                }
            }
            return d.Fail(Hello.JsonAdapter().DecodeFromJson(obj, d));
        }
    }

    public static IJsonAdapter<IMessage> JsonAdapter()
    {
        return new MessageJsonAdapter();
    }
}

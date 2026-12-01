using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Hello : IMessage
{
    private readonly string text;

    public Hello(string text)
    {
        this.text = text;
    }

    public string Text
    {
        get
        {
            return this.text;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("text");
        p.StringValue(this.text);
        p.ObjectKey("kind");
        p.StringValue("hello");
        p.EndObject();
    }

    public static Hello? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
        string text;
        string? subject2 = Optional.OrNull<string>(d.DecodeProperty(obj, "text", JsonGlobal.StringJsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            text = subject2;
        }
        return new Hello(text);
    }

    public static IJsonAdapter<Hello> JsonAdapter()
    {
        return new HelloJsonAdapter();
    }
}

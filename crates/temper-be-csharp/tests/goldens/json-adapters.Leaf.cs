using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Leaf : ITree
{
    private readonly Positive value;

    public Leaf(Positive value)
    {
        this.value = value;
    }

    public Positive Value
    {
        get
        {
            return this.value;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("value");
        Positive.JsonAdapter().EncodeToJson(this.value, p);
        p.EndObject();
    }

    public static Leaf? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
        Positive value;
        Positive? subject2 = Optional.OrNull<Positive>(d.DecodeProperty(obj, "value", Positive.JsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            value = subject2;
        }
        return new Leaf(value);
    }

    public static IJsonAdapter<Leaf> JsonAdapter()
    {
        return new LeafJsonAdapter();
    }
}

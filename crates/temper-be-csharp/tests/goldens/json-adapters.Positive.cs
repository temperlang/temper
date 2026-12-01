using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Positive
{
    private readonly int n;

    public Positive(int n)
    {
        if (n <= 0)
        {
            throw Core.Panic("panic");
        }
        this.n = n;
    }

    public int N
    {
        get
        {
            return this.n;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("n");
        p.Int32_Value(this.n);
        p.EndObject();
    }

    public static Positive? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
        int n;
        int? subject2 = Optional.ToNullable<int>(d.DecodeProperty(obj, "n", JsonGlobal.Int32_JsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            n = subject2.Value;
        }
        return new Positive(n);
    }

    public static IJsonAdapter<Positive> JsonAdapter()
    {
        return new PositiveJsonAdapter();
    }
}

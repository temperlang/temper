using TemperLang.Std.Json;

namespace JsonAdapters;

internal class ByeJsonAdapter : IJsonAdapter<Bye>
{
    public ByeJsonAdapter()
    {
    }

    public void EncodeToJson(Bye x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    public Bye DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Bye.DecodeFromJson(t, d);
    }
}

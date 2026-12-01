using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class PositiveJsonAdapter : IJsonAdapter<Positive>
{
    public PositiveJsonAdapter()
    {
    }

    public void EncodeToJson(Positive x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Positive> IJsonAdapter<Positive>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Positive>(DecodeFromJson(t, d));
    }

    public Positive? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Positive.DecodeFromJson(t, d);
    }
}

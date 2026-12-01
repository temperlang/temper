using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class CelsiusJsonAdapter : IJsonAdapter<Celsius>
{
    public CelsiusJsonAdapter()
    {
    }

    public void EncodeToJson(Celsius x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Celsius> IJsonAdapter<Celsius>.DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Optional.Of<Celsius>(DecodeFromJson(t, ic));
    }

    public Celsius? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Celsius.DecodeFromJson(t, ic);
    }
}

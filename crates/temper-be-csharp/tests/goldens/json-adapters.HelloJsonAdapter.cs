using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class HelloJsonAdapter : IJsonAdapter<Hello>
{
    public HelloJsonAdapter()
    {
    }

    public void EncodeToJson(Hello x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Hello> IJsonAdapter<Hello>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Hello>(DecodeFromJson(t, d));
    }

    public Hello? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Hello.DecodeFromJson(t, d);
    }
}

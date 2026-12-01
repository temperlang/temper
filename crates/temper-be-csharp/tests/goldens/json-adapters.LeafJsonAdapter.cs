using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class LeafJsonAdapter : IJsonAdapter<Leaf>
{
    public LeafJsonAdapter()
    {
    }

    public void EncodeToJson(Leaf x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Leaf> IJsonAdapter<Leaf>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Leaf>(DecodeFromJson(t, d));
    }

    public Leaf? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Leaf.DecodeFromJson(t, d);
    }
}

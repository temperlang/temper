using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class TreeJsonAdapter : IJsonAdapter<ITree>
{
    public TreeJsonAdapter()
    {
    }

    public void EncodeToJson(ITree x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<ITree> IJsonAdapter<ITree>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<ITree>(DecodeFromJson(t, d));
    }

    public ITree? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return ITree.DecodeFromJson(t, d);
    }
}

using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class BranchJsonAdapter : IJsonAdapter<Branch>
{
    public BranchJsonAdapter()
    {
    }

    public void EncodeToJson(Branch x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Branch> IJsonAdapter<Branch>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Branch>(DecodeFromJson(t, d));
    }

    public Branch? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Branch.DecodeFromJson(t, d);
    }
}

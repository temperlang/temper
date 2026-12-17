using TemperLang.Std.Json;

namespace JsonAdapters;

internal class GapsJsonAdapter : IJsonAdapter<Gaps>
{
    public GapsJsonAdapter()
    {
    }

    public void EncodeToJson(Gaps x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    public Gaps DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Gaps.DecodeFromJson(t, ic);
    }
}

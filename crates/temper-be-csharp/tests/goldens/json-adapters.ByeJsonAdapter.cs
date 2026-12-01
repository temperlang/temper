using TemperLang.Core;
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

    Optional<Bye> IJsonAdapter<Bye>.DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Optional.Of<Bye>(DecodeFromJson(t, ic));
    }

    public Bye? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Bye.DecodeFromJson(t, ic);
    }
}

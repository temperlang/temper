using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class CircleJsonAdapter : IJsonAdapter<Circle>
{
    public CircleJsonAdapter()
    {
    }

    public void EncodeToJson(Circle x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Circle> IJsonAdapter<Circle>.DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Optional.Of<Circle>(DecodeFromJson(t, ic));
    }

    public Circle? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Circle.DecodeFromJson(t, ic);
    }
}

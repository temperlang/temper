using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class RectJsonAdapter : IJsonAdapter<Rect>
{
    public RectJsonAdapter()
    {
    }

    public void EncodeToJson(Rect x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Rect> IJsonAdapter<Rect>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Rect>(DecodeFromJson(t, d));
    }

    public Rect? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Rect.DecodeFromJson(t, d);
    }
}

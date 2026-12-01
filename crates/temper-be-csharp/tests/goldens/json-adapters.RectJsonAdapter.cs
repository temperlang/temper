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

    public Rect DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Rect.DecodeFromJson(t, d);
    }
}

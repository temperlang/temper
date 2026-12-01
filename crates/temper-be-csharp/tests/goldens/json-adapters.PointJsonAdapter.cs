using TemperLang.Std.Json;

namespace JsonAdapters;

internal class PointJsonAdapter : IJsonAdapter<Point>
{
    public PointJsonAdapter()
    {
    }

    public void EncodeToJson(Point x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    public Point DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Point.DecodeFromJson(t, d);
    }
}

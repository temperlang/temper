using TemperLang.Core;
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

    Optional<Point> IJsonAdapter<Point>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<Point>(DecodeFromJson(t, d));
    }

    public Point? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Point.DecodeFromJson(t, d);
    }
}

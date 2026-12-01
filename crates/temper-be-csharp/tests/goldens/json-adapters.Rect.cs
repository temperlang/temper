using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Rect : IShape
{
    private readonly int width;
    private readonly int height;

    public Rect(int width, int height)
    {
        this.width = width;
        this.height = height;
    }

    public int Width
    {
        get
        {
            return this.width;
        }
    }

    public int Height
    {
        get
        {
            return this.height;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("width");
        p.Int32_Value(this.width);
        p.ObjectKey("height");
        p.Int32_Value(this.height);
        p.EndObject();
    }

    public static Rect DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        JsonObject obj = d.ExpectObject(t);
        int width = JsonGlobal.Int32_JsonAdapter().DecodeFromJson(d.ExpectProperty(obj, "width"), d);
        int height = JsonGlobal.Int32_JsonAdapter().DecodeFromJson(d.ExpectProperty(obj, "height"), d);
        return new Rect(width, height);
    }

    public static IJsonAdapter<Rect> JsonAdapter()
    {
        return new RectJsonAdapter();
    }
}

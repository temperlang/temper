using TemperLang.Core;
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

    public static Rect? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        JsonObject obj;
        JsonObject? subject = d.ExpectObject(t);
        if (subject == null)
        {
            return null;
        }
        else
        {
            obj = subject;
        }
        int width;
        int? subject2 = Optional.ToNullable<int>(d.DecodeProperty(obj, "width", JsonGlobal.Int32_JsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            width = subject2.Value;
        }
        int height;
        int? subject3 = Optional.ToNullable<int>(d.DecodeProperty(obj, "height", JsonGlobal.Int32_JsonAdapter()));
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            height = subject3.Value;
        }
        return new Rect(width, height);
    }

    public static IJsonAdapter<Rect> JsonAdapter()
    {
        return new RectJsonAdapter();
    }
}

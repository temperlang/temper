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

    public static Rect? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        JsonObject obj;
        if (t is JsonObject)
        {
            obj = (JsonObject)t;
        }
        else
        {
            return null;
        }
        IJsonSyntaxTree widthTree;
        IJsonSyntaxTree? subject = obj.PropertyValueOrNull("width");
        if (subject == null)
        {
            return null;
        }
        else
        {
            widthTree = subject;
        }
        IJsonNumeric widthJson;
        if (widthTree is IJsonNumeric)
        {
            widthJson = (IJsonNumeric)widthTree;
        }
        else
        {
            return null;
        }
        int width;
        int? subject2 = widthJson.AsInt32();
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            width = subject2.Value;
        }
        IJsonSyntaxTree heightTree;
        IJsonSyntaxTree? subject3 = obj.PropertyValueOrNull("height");
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            heightTree = subject3;
        }
        IJsonNumeric heightJson;
        if (heightTree is IJsonNumeric)
        {
            heightJson = (IJsonNumeric)heightTree;
        }
        else
        {
            return null;
        }
        int height;
        int? subject4 = heightJson.AsInt32();
        if (subject4 == null)
        {
            return null;
        }
        else
        {
            height = subject4.Value;
        }
        return new Rect(width, height);
    }

    public static IJsonAdapter<Rect> JsonAdapter()
    {
        return new RectJsonAdapter();
    }
}

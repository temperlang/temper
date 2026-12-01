using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Celsius
{
    private readonly int degrees;

    public Celsius(int degrees)
    {
        this.degrees = degrees;
    }

    public int Degrees
    {
        get
        {
            return this.degrees;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.Int32_Value(this.degrees);
    }

    public static Celsius DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return new Celsius(JsonGlobal.Int32_JsonAdapter().DecodeFromJson(t, d));
    }

    public static IJsonAdapter<Celsius> JsonAdapter()
    {
        return new CelsiusJsonAdapter();
    }
}

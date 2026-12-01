using TemperLang.Core;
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

    public static Celsius? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        int t2;
        int? subject7 = Optional.ToNullable<int>(JsonGlobal.Int32_JsonAdapter().DecodeFromJson(t, d));
        if (subject7 == null)
        {
            return null;
        }
        else
        {
            t2 = subject7.Value;
        }
        return new Celsius(t2);
    }

    public static IJsonAdapter<Celsius> JsonAdapter()
    {
        return new CelsiusJsonAdapter();
    }
}

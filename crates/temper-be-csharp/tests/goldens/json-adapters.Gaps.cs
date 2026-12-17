using System.Collections.Generic;
using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Gaps
{
    private readonly IReadOnlyList<Optional<int>> counts;
    private readonly IReadOnlyList<Optional<string>> names;

    public Gaps(IReadOnlyList<Optional<int>> counts, IReadOnlyList<Optional<string>> names)
    {
        this.counts = counts;
        this.names = names;
    }

    public IReadOnlyList<Optional<int>> Counts
    {
        get
        {
            return this.counts;
        }
    }

    public IReadOnlyList<Optional<string>> Names
    {
        get
        {
            return this.names;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("counts");
        JsonGlobal.ListJsonAdapter(new OrNullJsonAdapter<int>(JsonGlobal.Int32_JsonAdapter())).EncodeToJson(this.counts, p);
        p.ObjectKey("names");
        JsonGlobal.ListJsonAdapter(new OrNullJsonAdapter<string>(JsonGlobal.StringJsonAdapter())).EncodeToJson(this.names, p);
        p.EndObject();
    }

    public static Gaps DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        JsonObject obj = (JsonObject)t;
        IReadOnlyList<Optional<int>> counts = JsonGlobal.ListJsonAdapter(new OrNullJsonAdapter<int>(JsonGlobal.Int32_JsonAdapter())).DecodeFromJson(obj.PropertyValueOrBubble("counts"), ic);
        IReadOnlyList<Optional<string>> names = JsonGlobal.ListJsonAdapter(new OrNullJsonAdapter<string>(JsonGlobal.StringJsonAdapter())).DecodeFromJson(obj.PropertyValueOrBubble("names"), ic);
        return new Gaps(counts, names);
    }

    public static IJsonAdapter<Gaps> JsonAdapter()
    {
        return new GapsJsonAdapter();
    }
}

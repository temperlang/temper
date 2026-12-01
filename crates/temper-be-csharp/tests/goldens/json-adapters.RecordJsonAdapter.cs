using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class RecordJsonAdapter : IJsonAdapter<Record>
{
    public RecordJsonAdapter()
    {
    }

    public void EncodeToJson(Record x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<Record> IJsonAdapter<Record>.DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Optional.Of<Record>(DecodeFromJson(t, ic));
    }

    public Record? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Record.DecodeFromJson(t, ic);
    }
}

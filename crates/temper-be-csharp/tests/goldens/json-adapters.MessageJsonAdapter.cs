using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class MessageJsonAdapter : IJsonAdapter<IMessage>
{
    public MessageJsonAdapter()
    {
    }

    public void EncodeToJson(IMessage x, IJsonProducer p)
    {
        x.EncodeToJson(p);
    }

    Optional<IMessage> IJsonAdapter<IMessage>.DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return Optional.Of<IMessage>(DecodeFromJson(t, d));
    }

    public IMessage? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        return IMessage.DecodeFromJson(t, d);
    }
}

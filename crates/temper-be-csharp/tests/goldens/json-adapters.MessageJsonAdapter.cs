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

    Optional<IMessage> IJsonAdapter<IMessage>.DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return Optional.Of<IMessage>(DecodeFromJson(t, ic));
    }

    public IMessage? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        return IMessage.DecodeFromJson(t, ic);
    }
}

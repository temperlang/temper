using TemperLang.Core;

namespace BytesHost;

public class Packet
{
    private readonly byte[] payloadStored;

    public byte[] Payload
    {
        get
        {
            return BytesSupport.Copy(this.payloadStored);
        }
    }

    public Packet(byte[] payload)
    {
        payload = BytesSupport.Copy(payload);
        this.payloadStored = payload;
    }
}

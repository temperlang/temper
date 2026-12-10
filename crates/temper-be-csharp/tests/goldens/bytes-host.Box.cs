using TemperLang.Core;

namespace BytesHost;

public class Box
{
    private readonly byte[] stored;

    public Box(byte[] data)
    {
        data = BytesSupport.Copy(data);
        this.stored = data;
    }

    public byte[] BytesInner
    {
        get
        {
            return this.stored;
        }
    }

    public byte[] Bytes
    {
        get
        {
            return BytesSupport.Copy(this.BytesInner);
        }
    }

    public string Hex()
    {
        return BytesHostGlobal.ToHex(this.stored);
    }
}

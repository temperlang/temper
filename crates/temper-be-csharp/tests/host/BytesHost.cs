using System;
using System.Collections.Generic;
using BytesHost;

static string Hex(byte[] bytes) => Convert.ToHexString(bytes).ToLowerInvariant();

byte[] given = { 1, 2, 3 };
BytesHostGlobal.Keep(given);
given[0] = 9;
Console.WriteLine("Keep " + BytesHostGlobal.HeldHex());
BytesHostGlobal.KeepMaybe(given);
given[1] = 9;
Console.WriteLine("KeepMaybe " + BytesHostGlobal.HeldHex());
Box box = new Box(given);
given[2] = 9;
Console.WriteLine("Box " + box.Hex());
BytesHostGlobal.Held()[0] = 0;
Console.WriteLine("Held " + BytesHostGlobal.HeldHex());
byte[]? maybe = BytesHostGlobal.HeldIf(true);
if (maybe != null)
{
    maybe[0] = 0;
}
Console.WriteLine("HeldIf " + BytesHostGlobal.HeldHex() + " " + (BytesHostGlobal.HeldIf(false) == null));
box.Bytes[0] = 0;
Console.WriteLine("Box.Bytes " + box.Hex());

byte[] mine = { 4, 5 };
Console.WriteLine("Same " + ReferenceEquals(BytesHostGlobal.Same(mine), mine));
List<byte[]> parts = new List<byte[]> { new byte[] { 6 }, new byte[] { 7 } };
BytesHostGlobal.KeepAll(parts);
parts[0][0] = 0;
parts[1] = new byte[] { 0 };
Console.WriteLine("KeepAll " + BytesHostGlobal.KeptAllHex());
Packet packet = new Packet(given);
given[0] = 1;
packet.Payload[0] = 0;
Console.WriteLine("Packet.Payload " + Hex(packet.Payload));
BytesHostGlobal.Feed(new Keeper());
Console.WriteLine("Sink " + BytesHostGlobal.HeldHex());

sealed class Keeper : ISink
{
    public byte[]? Data;

    public void Take(byte[] data)
    {
        Data = data;
        data[0] = 0;
    }
}

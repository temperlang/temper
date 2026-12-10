// Times the generated `bytes` benchmarks against hand-written C# doing
// the same work, for temper-be-csharp's `bytes_benchmarks` test, as
// bench.mjs does for JavaScript: a warm-up run of each side that checks
// both give the same value, then 9 rounds, alternating which side goes
// first, and each side's median. Each side gives its value as text, so
// one check fits every workload.

using System;
using System.Buffers.Binary;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.Linq;
using System.Text;
using Bytesbench;

const int Rounds = 9;
const int Size = 1 << 20;
const int Records = Size / 7;
const int F32s = Size / 4;

byte[] input = new byte[Size];
for (int i = 0; i < Size; i++)
{
    input[i] = (byte)(i * 31 + 7);
}
string unit = "Temper é€\U0001F600 ";
string text = string.Concat(Enumerable.Repeat(unit, 4096));
byte[] valid = Encoding.UTF8.GetBytes(string.Concat(Enumerable.Repeat(unit, 61680)));
// Every fourth byte 0xFF, which no UTF-8 has, so each is one U+FFFD in
// every decoder.
byte[] invalid = new byte[Size];
for (int i = 0; i < Size; i++)
{
    if (i % 4 == 3)
    {
        invalid[i] = 0xFF;
    }
    else
    {
        invalid[i] = (byte)(0x41 + i % 26);
    }
}

static string Shown(long value) => value.ToString(CultureInfo.InvariantCulture);

static int HandSumI32Le(byte[] b)
{
    int sum = 0;
    for (int i = 0; i + 3 < b.Length; i += 4)
    {
        sum = unchecked(sum + BinaryPrimitives.ReadInt32LittleEndian(b.AsSpan(i)));
    }
    return sum;
}

static long HandSumU32Le(byte[] b)
{
    long sum = 0;
    for (int i = 0; i + 3 < b.Length; i += 4)
    {
        sum += BinaryPrimitives.ReadUInt32LittleEndian(b.AsSpan(i));
    }
    return sum;
}

static byte[] HandBuildRecords(int count)
{
    byte[] out_ = new byte[count * 7];
    for (int i = 0; i < count; i++)
    {
        int at = i * 7;
        out_[at] = (byte)i;
        BinaryPrimitives.WriteUInt16BigEndian(out_.AsSpan(at + 1), (ushort)i);
        BinaryPrimitives.WriteInt32LittleEndian(out_.AsSpan(at + 3), i);
    }
    return out_;
}

static byte[] HandBuildF32s(int count)
{
    byte[] out_ = new byte[count * 4];
    for (int i = 0; i < count; i++)
    {
        BinaryPrimitives.WriteSingleLittleEndian(out_.AsSpan(i * 4), (float)(i * 0.1));
    }
    return out_;
}

static int HandUtf8RoundTrips(string s, int times)
{
    UTF8Encoding strict = new UTF8Encoding(false, true);
    int total = 0;
    for (int i = 0; i < times; i++)
    {
        string back = strict.GetString(strict.GetBytes(s));
        total += strict.GetByteCount(back);
    }
    return total;
}

var workloads = new List<(string Name, Func<string> Temper, Func<string> Hand)>
{
    ("typed reads, i32", () => Shown(BytesbenchGlobal.SumI32_Le(input)), () => Shown(HandSumI32Le(input))),
    ("typed reads, u32", () => Shown(BytesbenchGlobal.SumU32_Le(input)), () => Shown(HandSumU32Le(input))),
    ("an export that only reads 1 MiB", () => Shown(BytesbenchGlobal.LengthOf(input)), () => Shown(input.Length)),
    ("an export that stores 1 MiB", () => Shown(BytesbenchGlobal.StoreLength(input)), () => Shown(input.Length)),
    ("builder appends", () => Shown(BytesbenchGlobal.BuildRecords(Records).Length), () => Shown(HandBuildRecords(Records).Length)),
    ("f32 appends", () => Shown(BytesbenchGlobal.BuildFloats(F32s).Length), () => Shown(HandBuildF32s(F32s).Length)),
    ("utf-8 round trips", () => Shown(BytesbenchGlobal.Utf8_RoundTrips(text, 64)), () => Shown(HandUtf8RoundTrips(text, 64))),
    ("lossy decode, 1 MiB valid", () => BytesbenchGlobal.DecodeLossy(valid), () => Encoding.UTF8.GetString(valid)),
    ("lossy decode, 1 MiB 25% invalid", () => BytesbenchGlobal.DecodeLossy(invalid), () => Encoding.UTF8.GetString(invalid)),
    ("hex round trip, 1 MiB", () => Shown(BytesbenchGlobal.HexRoundTrip(input)), () => Shown(Convert.FromHexString(Convert.ToHexString(input)).Length)),
    ("base64 round trip, 1 MiB", () => Shown(BytesbenchGlobal.Base64_RoundTrip(input)), () => Shown(Convert.FromBase64String(Convert.ToBase64String(input)).Length)),
};

static double Ms(Func<string> f)
{
    Stopwatch watch = Stopwatch.StartNew();
    f();
    return watch.Elapsed.TotalMilliseconds;
}

static double Median(List<double> xs)
{
    List<double> sorted = xs.OrderBy(x => x).ToList();
    return sorted[sorted.Count / 2];
}

static string Times(List<double> xs) =>
    string.Join(" ", xs.Select(x => x.ToString("F2", CultureInfo.InvariantCulture)));

foreach (var (name, temper, hand) in workloads)
{
    if (temper() != hand())
    {
        throw new InvalidOperationException($"{name}: Temper and hand-written values differ");
    }
    List<double> temperTimes = new List<double>();
    List<double> handTimes = new List<double>();
    for (int round = 0; round < Rounds; round++)
    {
        if (round % 2 == 0)
        {
            temperTimes.Add(Ms(temper));
            handTimes.Add(Ms(hand));
        }
        else
        {
            handTimes.Add(Ms(hand));
            temperTimes.Add(Ms(temper));
        }
    }
    double t = Median(temperTimes);
    double h = Median(handTimes);
    Console.WriteLine($"{name}: temper ms {Times(temperTimes)}");
    Console.WriteLine($"{name}: hand ms {Times(handTimes)}");
    Console.WriteLine(string.Format(CultureInfo.InvariantCulture, "{0}: median temper {1:F2} hand {2:F2} ratio {3:F2}", name, t, h, t / h));
}

using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;
using TemperLang.Core;
using TemperLang.Std.Binary;

namespace BinaryStd;

public static class BinaryStdGlobal
{
    internal static byte[] BytesOf(IReadOnlyList<int> values)
    {
        BytesBuilder b = BytesSupport.NewBuilder();
        {
            int length = values.Count;
            int i = 0;
            while (i < length)
            {
                int v = Listed.Get(values, i);
                i = i + 1;
                BytesSupport.AppendU8(b, v);
            }
        }
        return BytesSupport.ToBytes(b);
    }

    static BinaryStdGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("BinaryStd");
        {
            int n = 0;
            while (n <= 6)
            {
                byte[] bytes = BytesSupport.Slice(BytesSupport.ToUtf8("foobar"), 0, n);
                string base64 = BinaryGlobal.ToBase64(bytes);
                byte[] back;
                try
                {
                    back = BinaryGlobal.FromBase64(base64);
                }
                catch
                {
                    back = BytesOf(Listed.CreateReadOnlyList<int>(238));
                }
                string digits = BinaryGlobal.ToHex(bytes);
                byte[] again;
                try
                {
                    again = BinaryGlobal.FromHex(digits);
                }
                catch
                {
                    again = BytesOf(Listed.CreateReadOnlyList<int>(238));
                }
                console.Log("[" + base64 + "] [" + digits + "] " + (BytesSupport.Eq(back, bytes) ? "true" : "false") + " " + (BytesSupport.Eq(again, bytes) ? "true" : "false"));
                n = n + 1;
            }
        }
        byte[] foobar = BytesSupport.ToUtf8("foobar");
        byte[] upper;
        try
        {
            upper = BinaryGlobal.FromHex("666F6F626172");
        }
        catch
        {
            upper = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        console.Log(BytesSupport.Eq(upper, foobar) ? "true" : "false");
        {
            IReadOnlyList<string> list = Listed.CreateReadOnlyList<string>("Zm9v YmFy", "Zg=", "Zg===", "Zm9vYg==Zg==", "Zh==", "Zm8_", "Z");
            int length = list.Count;
            int i3 = 0;
            while (i3 < length)
            {
                string text = Listed.Get(list, i3);
                i3 = i3 + 1;
                byte[] t1;
                try
                {
                    t1 = BinaryGlobal.FromBase64(text);
                }
                catch
                {
                    t1 = BytesOf(Listed.CreateReadOnlyList<int>());
                }
                console.Log(text + ": " + t1.Length.ToString(CultureInfo.InvariantCulture));
            }
        }
        byte[] ff = BytesOf(Listed.CreateReadOnlyList<int>(255, 254));
        byte[] urlDecoded;
        try
        {
            urlDecoded = BinaryGlobal.FromBase64_Url("__4");
        }
        catch
        {
            urlDecoded = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        byte[] urlPadded;
        try
        {
            urlPadded = BinaryGlobal.FromBase64_Url("__4=");
        }
        catch
        {
            urlPadded = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        console.Log(BinaryGlobal.ToBase64(ff) + " " + BinaryGlobal.ToBase64_Url(ff) + " " + BinaryGlobal.ToHex(urlDecoded) + " " + urlPadded.Length.ToString(CultureInfo.InvariantCulture));
        byte[] odd;
        try
        {
            odd = BinaryGlobal.FromHex("abc");
        }
        catch
        {
            odd = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        byte[] spaced;
        try
        {
            spaced = BinaryGlobal.FromHex("ab cd");
        }
        catch
        {
            spaced = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        byte[] mixed;
        try
        {
            mixed = BinaryGlobal.FromHex("ABcd");
        }
        catch
        {
            mixed = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{odd.Length} {spaced.Length} {BinaryGlobal.ToHex(mixed)}"));
        BytesBuilder @out = BytesSupport.NewBuilder();
        BinaryGlobal.AppendUleb128(@out, 624485L);
        BinaryGlobal.AppendUleb128(@out, 150L);
        BinaryGlobal.AppendUleb128(@out, -1L);
        {
            IReadOnlyList<long> list2 = Listed.CreateReadOnlyList<long>(0L, -1L, 1L, -2L, 2147483647L, -2147483648L);
            int length2 = list2.Count;
            int i4 = 0;
            while (i4 < length2)
            {
                long v = Listed.Get(list2, i4);
                i4 = i4 + 1;
                BinaryGlobal.AppendZigzag(@out, v);
            }
        }
        byte[] varints = BytesSupport.ToBytes(@out);
        console.Log(BinaryGlobal.ToHex(varints));
        BytesReader reader = new BytesReader(varints);
        long t2;
        try
        {
            t2 = reader.ReadUleb128();
        }
        catch
        {
            t2 = -9L;
        }
        string value = t2.ToString(CultureInfo.InvariantCulture) + " ";
        long t3;
        try
        {
            t3 = reader.ReadUleb128();
        }
        catch
        {
            t3 = -9L;
        }
        string @string = value + t3.ToString(CultureInfo.InvariantCulture) + " ";
        long t4;
        try
        {
            t4 = reader.ReadUleb128();
        }
        catch
        {
            t4 = -9L;
        }
        console.Log(@string + BinaryGlobal.ToUnsignedString(t4) + " " + reader.Position.ToString(CultureInfo.InvariantCulture));
        StringBuilder zigzags = new StringBuilder();
        {
            int i = 0;
            while (i < 6)
            {
                long t5;
                try
                {
                    t5 = reader.ReadZigzag();
                }
                catch
                {
                    t5 = -9L;
                }
                zigzags.Append(" " + t5.ToString(CultureInfo.InvariantCulture));
                i = i + 1;
            }
        }
        console.Log("zigzag:" + zigzags.ToString() + " " + reader.Remaining.ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{BinaryGlobal.ZigzagEncode(2147483647L)} {BinaryGlobal.ZigzagEncode(-2147483648L)} {BinaryGlobal.ZigzagDecode(4294967295L)}"));
        BytesBuilder sixtyFiveBits = BytesSupport.NewBuilder();
        {
            int i2 = 0;
            while (i2 < 9)
            {
                BytesSupport.AppendU8(sixtyFiveBits, 128);
                i2 = i2 + 1;
            }
        }
        BytesSupport.AppendU8(sixtyFiveBits, 2);
        BytesReader tooLong = new BytesReader(BytesSupport.ToBytes(sixtyFiveBits));
        BytesReader truncated = new BytesReader(BytesOf(Listed.CreateReadOnlyList<int>(1, 229, 142)), 1);
        long t6;
        try
        {
            t6 = tooLong.ReadUleb128();
        }
        catch
        {
            t6 = -9L;
        }
        string @string2 = string.Create(CultureInfo.InvariantCulture, $"{t6} {tooLong.Position} ");
        long t7;
        try
        {
            t7 = truncated.ReadUleb128();
        }
        catch
        {
            t7 = -9L;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{@string2}{t7} {truncated.Position}"));
        BytesReader r = new BytesReader(BytesOf(Listed.CreateReadOnlyList<int>(1, 2, 3, 4, 5)));
        int t8;
        try
        {
            t8 = r.ReadU16_Be();
        }
        catch
        {
            t8 = -1;
        }
        string @string5 = t8.ToString(CultureInfo.InvariantCulture) + " ";
        int t9;
        try
        {
            t9 = r.ReadU16_Le();
        }
        catch
        {
            t9 = -1;
        }
        string @string4 = @string5 + t9.ToString(CultureInfo.InvariantCulture) + " ";
        int t10;
        try
        {
            t10 = r.ReadU16_Be();
        }
        catch
        {
            t10 = -1;
        }
        string @string3 = string.Create(CultureInfo.InvariantCulture, $"{@string4}{t10} {r.Position} {r.Remaining} ");
        byte[] t11;
        try
        {
            t11 = r.ReadBytes(1);
        }
        catch
        {
            t11 = BytesOf(Listed.CreateReadOnlyList<int>());
        }
        console.Log(@string3 + BinaryGlobal.ToHex(t11) + " " + r.Remaining.ToString(CultureInfo.InvariantCulture));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{BinaryGlobal.ToUnsignedString(-1L)} {BinaryGlobal.CompareUnsigned(-1L, 1L)} {BinaryGlobal.CompareUnsigned(1L, -1L)} {BinaryGlobal.CompareUnsigned(-2L, -2L)}"));
        long tenth;
        try
        {
            tenth = BinaryGlobal.DivUnsigned(-1L, 10L);
        }
        catch
        {
            tenth = 0L;
        }
        long lastDigit;
        try
        {
            lastDigit = BinaryGlobal.RemUnsigned(-1L, 10L);
        }
        catch
        {
            lastDigit = 0L;
        }
        long byHuge;
        try
        {
            byHuge = BinaryGlobal.DivUnsigned(-1L, -2L);
        }
        catch
        {
            byHuge = 0L;
        }
        long smallByHuge;
        try
        {
            smallByHuge = BinaryGlobal.DivUnsigned(5L, -2L);
        }
        catch
        {
            smallByHuge = 0L;
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{tenth} {lastDigit} {byHuge} {smallByHuge}"));
    }
}

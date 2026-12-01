using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

public static class JsonAdaptersGlobal
{
    internal static readonly ILoggingConsole console;

    internal static string Encode<T>(IJsonAdapter<T> adapter, T value)
    {
        JsonTextProducer p = new JsonTextProducer();
        adapter.EncodeToJson(value, p);
        return p.ToJsonString();
    }

    internal static Optional<T> Decode<T>(IJsonAdapter<T> adapter, string text)
    {
        IJsonSyntaxTree t1;
        IJsonSyntaxTree? subject1 = JsonGlobal.ParseJson(text);
        if (subject1 == null)
        {
            return Optional<T>.None;
        }
        else
        {
            t1 = subject1;
        }
        return JsonGlobal.DecodeFromJson(adapter, t1, NullInterchangeContext.Instance);
    }

    internal static void RoundTrip<T>(IJsonAdapter<T> adapter, T value)
    {
        string text = Encode(adapter, value);
        T back;
        Optional<T> subject = Decode(adapter, text);
        T value2;
        if (!subject.HasValue)
        {
            throw Core.Panic("panic");
        }
        else
        {
            value2 = subject.Value;
        }
        back = value2;
        string again = Encode(adapter, back);
        console.Log(again == text ? text : text + " became " + again);
    }

    static JsonAdaptersGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("JsonAdapters");
        RoundTrip(Point.JsonAdapter(), new Point(1, -2));
        RoundTrip(Record.JsonAdapter(), new Record("Ada", true, 1.5, 123456789012L, null, Listed.CreateReadOnlyList<Point>(new Point(3, 4))));
        IReadOnlyList<IShape> shapes = Listed.CreateReadOnlyList<IShape>(new Circle(2), new Rect(3, 4));
        RoundTrip(JsonGlobal.ListJsonAdapter(IShape.JsonAdapter()), shapes);
        IReadOnlyList<IMessage> messages = Listed.CreateReadOnlyList<IMessage>(new Hello("hi"), new Bye("so long"));
        RoundTrip(JsonGlobal.ListJsonAdapter(IMessage.JsonAdapter()), messages);
        RoundTrip(Celsius.JsonAdapter(), new Celsius(21));
        ITree tree = new Branch(new Leaf(new Positive(1)), new Branch(new Leaf(new Positive(2)), new Leaf(new Positive(3))));
        RoundTrip(ITree.JsonAdapter(), tree);
        IShape shape;
        IShape? subject = Optional.OrNull<IShape>(Decode(IShape.JsonAdapter(), "{\"height\": 6, \"width\": 5}"));
        IShape value;
        if (subject == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            value = subject;
        }
        shape = value;
        {
            if (shape is Rect)
            {
                console.Log(string.Create(CultureInfo.InvariantCulture, $"rect {((Rect)shape).Width}x{((Rect)shape).Height}"));
            }
            else
            {
                console.Log("not a rect");
            }
        }
        Record record;
        Record? subject2 = Optional.OrNull<Record>(Decode(Record.JsonAdapter(), "{\"name\": \"Bo\", \"is-active\": false, \"score\": 2, \"big\": 7, \"nickname\": \"B\", \"points\": []}"));
        Record record2;
        if (subject2 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            record2 = subject2;
        }
        record = record2;
        string @string = record.Name + " " + (record.Active ? "true" : "false") + " ";
        string? subject31 = record.Nickname;
        console.Log(@string + (subject31 == null ? "none" : subject31) + " " + record.Points.Count.ToString(CultureInfo.InvariantCulture));
        Point? noY = Optional.OrNull<Point>(Decode(Point.JsonAdapter(), "{\"x\": 1}"));
        console.Log(noY == null ? "no y" : "decoded");
        IMessage? noKind = Optional.OrNull<IMessage>(Decode(IMessage.JsonAdapter(), "{\"kind\": \"what\", \"text\": \"?\"}"));
        console.Log(noKind == null ? "no such kind" : "decoded");
        Point? notPoint = Optional.OrNull<Point>(Decode(Point.JsonAdapter(), "[1, 2]"));
        IReadOnlyList<Point>? badPoints = Optional.OrNull<IReadOnlyList<Point>>(Decode(JsonGlobal.ListJsonAdapter(Point.JsonAdapter()), "[{\"x\": 1, \"y\": 2}, {\"x\": true, \"y\": 2}]"));
        Record? badRecord = Optional.OrNull<Record>(Decode(Record.JsonAdapter(), "{\"name\": \"Cy\", \"is-active\": true, \"score\": 1, \"big\": 1, \"nickname\": null, \"points\": [{\"x\": 1}]}"));
        console.Log((notPoint == null ? "true" : "false") + " " + (badPoints == null ? "true" : "false") + " " + (badRecord == null ? "true" : "false"));
        Positive? notPositive = Optional.OrNull<Positive>(Decode(Positive.JsonAdapter(), "{\"n\": \"one\"}"));
        ITree? noTree = Optional.OrNull<ITree>(Decode(ITree.JsonAdapter(), "{\"other\": 1}"));
        ITree? badLeaf = Optional.OrNull<ITree>(Decode(ITree.JsonAdapter(), "{\"left\": {\"value\": {\"n\": 1}}, \"right\": {\"value\": []}}"));
        console.Log((notPositive == null ? "true" : "false") + " " + (noTree == null ? "true" : "false") + " " + (badLeaf == null ? "true" : "false"));
    }
}

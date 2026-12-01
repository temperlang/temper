using System.Collections.Generic;
using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Record
{
    private readonly string name;
    private readonly bool active;
    private readonly double score;
    private readonly long big;
    private readonly string? nickname;
    private readonly IReadOnlyList<Point> points;

    public Record(string name, bool active, double score, long big, string? nickname, IReadOnlyList<Point> points)
    {
        this.name = name;
        this.active = active;
        this.score = score;
        this.big = big;
        this.nickname = nickname;
        this.points = points;
    }

    public string Name
    {
        get
        {
            return this.name;
        }
    }

    public bool Active
    {
        get
        {
            return this.active;
        }
    }

    public double Score
    {
        get
        {
            return this.score;
        }
    }

    public long Big
    {
        get
        {
            return this.big;
        }
    }

    public string? Nickname
    {
        get
        {
            return this.nickname;
        }
    }

    public IReadOnlyList<Point> Points
    {
        get
        {
            return this.points;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("name");
        p.StringValue(this.name);
        p.ObjectKey("is-active");
        p.BooleanValue(this.active);
        p.ObjectKey("score");
        p.Float64_Value(this.score);
        p.ObjectKey("big");
        p.Int64_Value(this.big);
        p.ObjectKey("nickname");
        new OrNullJsonAdapter<string>(JsonGlobal.StringJsonAdapter()).EncodeToJson(Optional.Of<string>(this.nickname), p);
        p.ObjectKey("points");
        JsonGlobal.ListJsonAdapter(Point.JsonAdapter()).EncodeToJson(this.points, p);
        p.EndObject();
    }

    public static Record? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
    {
        JsonObject obj;
        JsonObject? subject = d.ExpectObject(t);
        if (subject == null)
        {
            return null;
        }
        else
        {
            obj = subject;
        }
        string name;
        string? subject2 = Optional.OrNull<string>(d.DecodeProperty(obj, "name", JsonGlobal.StringJsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            name = subject2;
        }
        bool active;
        bool? subject3 = Optional.ToNullable<bool>(d.DecodeProperty(obj, "is-active", JsonGlobal.BooleanJsonAdapter()));
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            active = subject3.Value;
        }
        double score;
        double? subject4 = Optional.ToNullable<double>(d.DecodeProperty(obj, "score", JsonGlobal.Float64_JsonAdapter()));
        if (subject4 == null)
        {
            return null;
        }
        else
        {
            score = subject4.Value;
        }
        long big;
        long? subject5 = Optional.ToNullable<long>(d.DecodeProperty(obj, "big", JsonGlobal.Int64_JsonAdapter()));
        if (subject5 == null)
        {
            return null;
        }
        else
        {
            big = subject5.Value;
        }
        string? nickname = Optional.OrNull<string>(Optional.Flatten<string>(d.DecodeProperty(obj, "nickname", new OrNullJsonAdapter<string>(JsonGlobal.StringJsonAdapter()))));
        if (d.Failed)
        {
            return null;
        }
        IReadOnlyList<Point> points;
        IReadOnlyList<Point>? subject6 = Optional.OrNull<IReadOnlyList<Point>>(d.DecodeProperty(obj, "points", JsonGlobal.ListJsonAdapter(Point.JsonAdapter())));
        if (subject6 == null)
        {
            return null;
        }
        else
        {
            points = subject6;
        }
        return new Record(name, active, score, big, nickname, points);
    }

    public static IJsonAdapter<Record> JsonAdapter()
    {
        return new RecordJsonAdapter();
    }
}

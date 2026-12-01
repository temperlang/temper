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

    public static Record? DecodeFromJson(IJsonSyntaxTree t, IInterchangeContext ic)
    {
        JsonObject obj;
        if (t is JsonObject)
        {
            obj = (JsonObject)t;
        }
        else
        {
            return null;
        }
        IJsonSyntaxTree nameTree;
        IJsonSyntaxTree? subject = obj.PropertyValueOrNull("name");
        if (subject == null)
        {
            return null;
        }
        else
        {
            nameTree = subject;
        }
        JsonString nameJson;
        if (nameTree is JsonString)
        {
            nameJson = (JsonString)nameTree;
        }
        else
        {
            return null;
        }
        string name = nameJson.Content;
        IJsonSyntaxTree activeTree;
        IJsonSyntaxTree? subject2 = obj.PropertyValueOrNull("is-active");
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            activeTree = subject2;
        }
        JsonBoolean activeJson;
        if (activeTree is JsonBoolean)
        {
            activeJson = (JsonBoolean)activeTree;
        }
        else
        {
            return null;
        }
        bool active = activeJson.Content;
        IJsonSyntaxTree scoreTree;
        IJsonSyntaxTree? subject3 = obj.PropertyValueOrNull("score");
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            scoreTree = subject3;
        }
        IJsonNumeric scoreJson;
        if (scoreTree is IJsonNumeric)
        {
            scoreJson = (IJsonNumeric)scoreTree;
        }
        else
        {
            return null;
        }
        double score;
        double? subject4 = scoreJson.AsFloat64();
        if (subject4 == null)
        {
            return null;
        }
        else
        {
            score = subject4.Value;
        }
        IJsonSyntaxTree bigTree;
        IJsonSyntaxTree? subject5 = obj.PropertyValueOrNull("big");
        if (subject5 == null)
        {
            return null;
        }
        else
        {
            bigTree = subject5;
        }
        IJsonNumeric bigJson;
        if (bigTree is IJsonNumeric)
        {
            bigJson = (IJsonNumeric)bigTree;
        }
        else
        {
            return null;
        }
        long big;
        long? subject6 = bigJson.AsInt64();
        if (subject6 == null)
        {
            return null;
        }
        else
        {
            big = subject6.Value;
        }
        IJsonSyntaxTree nicknameTree;
        IJsonSyntaxTree? subject7 = obj.PropertyValueOrNull("nickname");
        if (subject7 == null)
        {
            return null;
        }
        else
        {
            nicknameTree = subject7;
        }
        string? nickname;
        if (nicknameTree is JsonNull)
        {
            nickname = null;
        }
        else
        {
            string? subject8 = Optional.OrNull<string>(JsonGlobal.StringJsonAdapter().DecodeFromJson(nicknameTree, ic));
            if (subject8 == null)
            {
                return null;
            }
            else
            {
                nickname = subject8;
            }
        }
        IReadOnlyList<Point> points;
        IJsonAdapter<IReadOnlyList<Point>> listJsonAdapter = JsonGlobal.ListJsonAdapter(Point.JsonAdapter());
        IJsonSyntaxTree t21;
        IJsonSyntaxTree? subject10 = obj.PropertyValueOrNull("points");
        if (subject10 == null)
        {
            return null;
        }
        else
        {
            t21 = subject10;
        }
        IReadOnlyList<Point>? subject9 = Optional.OrNull<IReadOnlyList<Point>>(listJsonAdapter.DecodeFromJson(t21, ic));
        if (subject9 == null)
        {
            return null;
        }
        else
        {
            points = subject9;
        }
        return new Record(name, active, score, big, nickname, points);
    }

    public static IJsonAdapter<Record> JsonAdapter()
    {
        return new RecordJsonAdapter();
    }
}

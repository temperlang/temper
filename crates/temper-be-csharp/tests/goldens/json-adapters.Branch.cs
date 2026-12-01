using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonAdapters;

internal class Branch : ITree
{
    private readonly ITree left;
    private readonly ITree right;

    public Branch(ITree left, ITree right)
    {
        this.left = left;
        this.right = right;
    }

    public ITree Left
    {
        get
        {
            return this.left;
        }
    }

    public ITree Right
    {
        get
        {
            return this.right;
        }
    }

    public void EncodeToJson(IJsonProducer p)
    {
        p.StartObject();
        p.ObjectKey("left");
        ITree.JsonAdapter().EncodeToJson(this.left, p);
        p.ObjectKey("right");
        ITree.JsonAdapter().EncodeToJson(this.right, p);
        p.EndObject();
    }

    public static Branch? DecodeFromJson(IJsonSyntaxTree t, JsonDecodingContext d)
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
        ITree left;
        ITree? subject2 = Optional.OrNull<ITree>(d.DecodeProperty(obj, "left", ITree.JsonAdapter()));
        if (subject2 == null)
        {
            return null;
        }
        else
        {
            left = subject2;
        }
        ITree right;
        ITree? subject3 = Optional.OrNull<ITree>(d.DecodeProperty(obj, "right", ITree.JsonAdapter()));
        if (subject3 == null)
        {
            return null;
        }
        else
        {
            right = subject3;
        }
        return new Branch(left, right);
    }

    public static IJsonAdapter<Branch> JsonAdapter()
    {
        return new BranchJsonAdapter();
    }
}

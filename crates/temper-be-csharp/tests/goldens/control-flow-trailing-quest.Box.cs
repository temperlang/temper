using TemperLang.Core;

namespace TrailingQuest;

internal class Box
{
    private readonly string label;
    private readonly Box? inner;

    public Box(string label, Box? inner)
    {
        this.label = label;
        this.inner = inner;
    }

    public string Label
    {
        get
        {
            return this.label;
        }
    }

    public Box? Inner
    {
        get
        {
            return this.inner;
        }
    }

    public int? Depth
    {
        get
        {
            Box t6;
            Box? subject8 = this.inner;
            if (subject8 == null)
            {
                return null;
            }
            else
            {
                t6 = subject8;
            }
            return t6.LabelLength() + 1;
        }
    }

    public int LabelLength()
    {
        return StringUtil.CountBetween(this.label, 0, this.label.Length);
    }
}

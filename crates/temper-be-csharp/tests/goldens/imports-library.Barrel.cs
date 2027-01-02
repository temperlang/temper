using Modules.Helpers;

namespace ImportsLibrary;

internal class Barrel : ITank
{
    private readonly string name;
    private readonly int size;
    private int level;

    public Barrel(string name, int size, int level)
    {
        this.name = name;
        this.size = size;
        this.level = level;
    }

    public string Name
    {
        get
        {
            return this.name;
        }
    }

    public int Size
    {
        get
        {
            return this.size;
        }
    }

    public int Level
    {
        get
        {
            return this.level;
        }
        set
        {
            this.level = value;
        }
    }

    public int Drain()
    {
        this.level = this.level - 1;
        return this.level;
    }
}

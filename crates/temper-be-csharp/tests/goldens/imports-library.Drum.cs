using Modules.Helpers;

namespace ImportsLibrary;

internal class Drum : ITank
{
    private int held;

    public Drum()
    {
        this.held = 0;
    }

    public string Name
    {
        get
        {
            return "d";
        }
    }

    public int Size
    {
        get
        {
            return 5;
        }
    }

    public int Level
    {
        get
        {
            return this.held;
        }
        set
        {
            this.held = value;
        }
    }

    public int Drain()
    {
        return 0;
    }
}

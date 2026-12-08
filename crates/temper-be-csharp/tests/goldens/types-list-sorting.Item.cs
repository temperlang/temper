namespace Sorting;

internal class Item
{
    private readonly int key;
    private readonly int index;

    public Item(int key, int index)
    {
        this.key = key;
        this.index = index;
    }

    public int Key
    {
        get
        {
            return this.key;
        }
    }

    public int Index
    {
        get
        {
            return this.index;
        }
    }
}

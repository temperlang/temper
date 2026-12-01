using System.Collections.Generic;
using TemperLang.Core;

namespace Libraries;

public class Grid
{
    private readonly int ncols;
    private readonly IReadOnlyList<double> values;

    public Grid(int ncols, IReadOnlyList<double> values)
    {
        this.ncols = ncols;
        this.values = values;
    }

    public int Ncols
    {
        get
        {
            return this.ncols;
        }
    }

    public IReadOnlyList<double> Values
    {
        get
        {
            return this.values;
        }
    }

    public double? Get(int i, int j)
    {
        int k = i * this.ncols + j;
        if (k >= this.values.Count)
        {
            return null;
        }
        return Listed.Get(this.values, k);
    }

    public static Grid? Parse(string s)
    {
        return LibrariesGlobal.ParseGrid(s);
    }
}

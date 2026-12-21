using System.Collections.Generic;

namespace SealedTypes;

public class ColorEnum
{
    private readonly IReadOnlyList<IColor> colors;

    public ColorEnum(IReadOnlyList<IColor> colors)
    {
        this.colors = colors;
    }

    public IReadOnlyList<IColor> Colors
    {
        get
        {
            return this.colors;
        }
    }
}

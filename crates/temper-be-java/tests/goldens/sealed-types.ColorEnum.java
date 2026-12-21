package sealed_types;

import java.util.List;

public final class ColorEnum {
    public final List<Color> colors;

    public ColorEnum(List<Color> colors) {
        this.colors = colors;
    }

    public List<Color> getColors() {
        return this.colors;
    }
}

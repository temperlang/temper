package libraries;

import java.util.List;
import temper.core.Core;

public final class Spelled {
    private final Spelling spelling;

    Spelled(Spelling spelling) {
        this.spelling = spelling;
    }

    public static Spelled spell(String text) {
        return new Spelled(new Spelling(text));
    }

    public Spelled getLouder() {
        return new Spelled(new Spelling(this.spelling.text + "!"));
    }

    public List<Spelled> twice() {
        return Core.listMapIntToObj(List.<Integer>of(1, 2), n -> new Spelled(new Spelling(this.spelling.text + n)));
    }

    public String getText() {
        return this.spelling.text;
    }
}

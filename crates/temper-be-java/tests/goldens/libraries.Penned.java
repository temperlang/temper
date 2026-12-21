package libraries;

public final class Penned {
    public final String text;
    private static final PenMaker maker = (text -> new Penned(text));

    Penned(String text) {
        this.text = text;
    }

    public String getText() {
        return this.text;
    }

    public static PenMaker getMaker() {
        return Penned.maker;
    }
}

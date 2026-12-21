package libraries;

public final class Loud {
    public final String text;

    Loud(String text) {
        this.text = text;
    }

    public static Loud shouted(String text) {
        return new Shout(text).raised();
    }

    public String getText() {
        return this.text;
    }
}

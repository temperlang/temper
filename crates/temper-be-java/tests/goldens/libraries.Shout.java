package libraries;

final class Shout {
    public final String text;

    public Shout(String text) {
        this.text = text;
    }

    public Loud raised() {
        return new Loud(this.text + "!");
    }

    public String getText() {
        return this.text;
    }
}

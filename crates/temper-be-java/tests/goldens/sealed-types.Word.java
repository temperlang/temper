package sealed_types;

public final class Word implements Token {
    public final String text;

    public Word(String text) {
        this.text = text;
    }

    public String getText() {
        return this.text;
    }
}

package content_tags;

public final class Picker {
    public final boolean strict;

    public Picker(boolean strict) {
        this.strict = strict;
    }

    public Escaper escaperFor(boolean inQuote, Callout callout) {
        if (this.strict && inQuote) {
            callout.apply("a value in quotes", false);
        }
        if (inQuote) {
            return new Both(TextEscaper.getInstance(), QuoteEscaper.getInstance());
        } else {
            return TextEscaper.getInstance();
        }
    }

    public boolean isStrict() {
        return this.strict;
    }
}

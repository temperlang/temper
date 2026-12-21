package sealed_types;

public final class Str implements Lit {
    public final String value;

    public Str(String value) {
        this.value = value;
    }

    public String getText() {
        return "'" + this.value + "'";
    }

    public String getValue() {
        return this.value;
    }
}

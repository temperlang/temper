package sealed_types;

public final class Num implements Lit {
    public final int value;

    public Num(int value) {
        this.value = value;
    }

    public String getText() {
        return Integer.toString(this.value);
    }

    public int getValue() {
        return this.value;
    }
}

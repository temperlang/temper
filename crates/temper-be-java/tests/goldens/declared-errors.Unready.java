package declared_errors;

final class Unready {
    public final int value;

    public Unready() {
        this.value = DeclaredErrorsGlobal.lookup("u");
    }

    public int getValue() {
        return this.value;
    }
}

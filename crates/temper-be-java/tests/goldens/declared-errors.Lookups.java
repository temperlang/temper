package declared_errors;

final class Lookups {
    public final int first;
    public final int second;

    public Lookups(String key) {
        this.first = DeclaredErrorsGlobal.lookup("a");
        this.second = DeclaredErrorsGlobal.lookup(key);
    }

    public int getFirst() {
        return this.first;
    }

    public int getSecond() {
        return this.second;
    }
}

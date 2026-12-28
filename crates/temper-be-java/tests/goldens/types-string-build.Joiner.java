package build;

final class Joiner {
    public final StringBuilder parts;
    private int count;

    public Joiner(StringBuilder parts) {
        this.parts = parts;
        this.count = 0;
    }

    private String separated(String s) {
        if (this.count > 0) {
            this.parts.append(", ");
        }
        this.count = this.count + 1;
        return s;
    }

    public void add(String s) {
        this.parts.append(this.separated(s));
    }

    public StringBuilder getParts() {
        return this.parts;
    }
}

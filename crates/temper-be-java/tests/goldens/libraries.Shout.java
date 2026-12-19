package libraries;

final class Shout {
    public final String name;

    public Shout(String name) {
        this.name = name;
    }

    public Casing casing() {
        return new Casing(this.name + "!");
    }

    public String getName() {
        return this.name;
    }
}

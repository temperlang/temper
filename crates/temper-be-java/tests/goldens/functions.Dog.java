package functions;

final class Dog implements Named {
    public final String name;

    public Dog(String name) {
        this.name = name;
    }

    public String getName() {
        return this.name;
    }
}

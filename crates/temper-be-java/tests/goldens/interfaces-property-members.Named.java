package property_members;

interface Named {
    String getName();

    default String greet() {
        return "Hi, " + this.getName();
    }
}

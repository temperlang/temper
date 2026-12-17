package test_fails;

@FunctionalInterface
interface Attempt {
    void apply() throws Oops;
}

package modules.helpers;

@FunctionalInterface
public interface Combine {
    String apply(String a, int k, String b);
}

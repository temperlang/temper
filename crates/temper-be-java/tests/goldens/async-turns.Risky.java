package async_turns;

@FunctionalInterface
public interface Risky {
    int apply(int n) throws Odd;
}

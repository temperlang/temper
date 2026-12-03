package async_turns;

@FunctionalInterface
public interface Tick {
    void apply(int i);
}

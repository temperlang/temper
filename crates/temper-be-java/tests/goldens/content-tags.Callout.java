package content_tags;

@FunctionalInterface
public interface Callout {
    void apply(String problem, boolean isError);
}

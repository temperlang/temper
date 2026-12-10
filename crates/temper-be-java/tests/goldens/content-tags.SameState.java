package content_tags;

@FunctionalInterface
public interface SameState {
    boolean apply(boolean a, boolean b);
}

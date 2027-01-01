package libraries;

@FunctionalInterface
public interface PenMaker {
    Penned apply(String text);
}

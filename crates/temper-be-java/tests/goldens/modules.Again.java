package modules;

import java.util.function.Function;

public interface Again extends On<Function<String, String>> {
    String apply(Function<String, String> f);
}

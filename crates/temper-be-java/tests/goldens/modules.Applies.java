package modules;

import java.util.function.Function;

public interface Applies {
    String apply(Function<String, String> f);
}

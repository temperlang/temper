package modules;

import java.util.function.Function;

public interface Steps {
    String apply(Function<String, String> f);
}

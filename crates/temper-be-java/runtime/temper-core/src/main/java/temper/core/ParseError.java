package temper.core;

/**
 * What a conversion throws for a value it can't convert. Its message says
 * what was wanted, as {@code invalid Int32}, without repeating the input.
 */
@SuppressWarnings("serial")
public final class ParseError extends CoreException {
    /**
     * @param message what was wanted, as {@code invalid Int32}
     */
    public ParseError(String message) {
        super(message);
    }
}

package temper.core;

/**
 * What making a string from a code point throws for one that isn't a
 * Unicode scalar value.
 */
@SuppressWarnings("serial")
public final class InvalidCodePoint extends CoreException {
    public InvalidCodePoint() {
        super("invalid code point");
    }
}

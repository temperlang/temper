package temper.core;

import java.lang.annotation.Documented;
import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

/**
 * The annotated element could be null under some circumstances.
 * Not a method's: before a result's type, as in
 * {@code <U> @Nullable U first(List<@Nullable U> ls)}, it's that type's
 * alone, which NullAway's inference of a call's type arguments from the
 * result needs.
 */
@Documented
@Target({
    ElementType.TYPE, ElementType.TYPE_USE, ElementType.FIELD,
    ElementType.PARAMETER, ElementType.LOCAL_VARIABLE
})
@Retention(RetentionPolicy.CLASS)
public @interface Nullable {
}

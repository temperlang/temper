package temper.core;

import java.lang.annotation.Documented;
import java.lang.annotation.ElementType;
import java.lang.annotation.Retention;
import java.lang.annotation.RetentionPolicy;
import java.lang.annotation.Target;

/**
 * The annotated field is never null once read, though no constructor or
 * static initializer of its own class sets it: the compiler that wrote
 * it sets it after construction, before any read, as a variable that
 * a lambda captures and that's set right after its cell is made, a state
 * machine's variable set in the step before the one that reads it, or a
 * static that the module's initializer sets from another class. Null
 * checkers can leave it out of their initialization checks (NullAway's
 * {@code ExcludedFieldAnnotations}).
 */
@Documented
@Target(ElementType.FIELD)
@Retention(RetentionPolicy.CLASS)
public @interface LateInit {
}

package generic_references;

import java.util.function.IntUnaryOperator;

@FunctionalInterface
interface IntLift {
    int apply(IntUnaryOperator f);
}

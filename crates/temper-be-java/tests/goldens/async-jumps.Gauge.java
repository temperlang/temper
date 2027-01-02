package async_jumps;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import temper.core.Core;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;

final class Gauge {
    public int level;

    public Gauge(int level) {
        this.level = level;
    }

    public void fill(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class TCell {
                int value;
            }
            final TCell t = new TCell();
            t.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = AsyncJumpsGlobal.soon(n);
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 1:
                            t.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            this.level = t.value;
                            AsyncJumpsGlobal.console.log("gauge " + this.level);
                            return DoneResult.get();
                        case 3:
                            try {
                                t.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    public int getLevel() {
        return this.level;
    }

    public void setLevel(int newLevel) {
        this.level = newLevel;
    }
}

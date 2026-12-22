package declared_errors;

import java.util.function.IntUnaryOperator;

final class Keyed {
    public final String key;

    public Keyed(String key) {
        this.key = key;
    }

    public int deep(int n) throws NotFound {
        class DownGroup {
            int down(int k) {
                if (k <= 0) {
                    return DeclaredErrorsGlobal.lookup(Keyed.this.key);
                } else {
                    return up(k - 1) + 1;
                }
            }

            int up(int k2) {
                return down(k2 - 1);
            }
        }
        DownGroup downGroup = new DownGroup();
        IntUnaryOperator down = downGroup::down;
        return down.applyAsInt(n);
    }

    public String getKey() {
        return this.key;
    }
}

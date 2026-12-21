package functions;

import java.util.function.IntUnaryOperator;

final class Countdown {
    public int left;

    public Countdown(int left) {
        this.left = left;
    }

    public Counter stepper() {
        class DownGroup {
            int down(int n) {
                if (n <= 0) {
                    return Countdown.this.left;
                } else {
                    Countdown.this.left = Countdown.this.left - 1;
                    return down(n - 1);
                }
            }
        }
        DownGroup downGroup = new DownGroup();
        IntUnaryOperator down = downGroup::down;
        return () -> down.applyAsInt(2);
    }

    public int getLeft() {
        return this.left;
    }

    public void setLeft(int newLeft) {
        this.left = newLeft;
    }
}

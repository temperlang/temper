package modules.helpers;

public interface Tank extends Vessel {
    int getSize();

    int getLevel();

    void setLevel(int value);

    int drain();
}

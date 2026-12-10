package bytes_host;

public final class Box {
    private final byte[] stored;

    public Box(byte[] data) {
        data = data.clone();
        this.stored = data;
    }

    public byte[] getBytesInner() {
        return this.stored;
    }

    public byte[] getBytes() {
        return this.getBytesInner().clone();
    }

    public String hex() {
        return BytesHostGlobal.toHex(this.stored);
    }
}

package bytes_host;

public final class Packet {
    private final byte[] payloadStored;

    public byte[] getPayload() {
        return this.payloadStored.clone();
    }

    public Packet(byte[] payload) {
        payload = payload.clone();
        this.payloadStored = payload;
    }
}

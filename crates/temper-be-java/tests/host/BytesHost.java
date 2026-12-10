package byteshost;

import bytes_host.Box;
import bytes_host.BytesHostGlobal;
import bytes_host.Packet;
import bytes_host.Sink;
import java.util.ArrayList;
import java.util.List;
import temper.core.Core;

public final class BytesHost {
    private BytesHost() {}

    private static String hex(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (byte b : bytes) {
            out.append(String.format("%02x", b & 0xFF));
        }
        return out.toString();
    }

    private static final class Keeper implements Sink {
        byte[] data;

        @Override
        public void take(byte[] data) {
            this.data = data;
            data[0] = 0;
        }
    }

    public static void main(String[] args) {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            BytesHostGlobal.heldHex();
        } finally {
            Core.endTopLevel();
        }
        byte[] given = {1, 2, 3};
        BytesHostGlobal.keep(given);
        given[0] = 9;
        System.out.println("keep " + BytesHostGlobal.heldHex());
        BytesHostGlobal.keepMaybe(given);
        given[1] = 9;
        System.out.println("keepMaybe " + BytesHostGlobal.heldHex());
        Box box = new Box(given);
        given[2] = 9;
        System.out.println("Box " + box.hex());
        BytesHostGlobal.held()[0] = 0;
        System.out.println("held " + BytesHostGlobal.heldHex());
        byte[] maybe = BytesHostGlobal.heldIf(true);
        if (maybe != null) {
            maybe[0] = 0;
        }
        System.out.println("heldIf " + BytesHostGlobal.heldHex() + " " + BytesHostGlobal.heldIf(false));
        box.getBytes()[0] = 0;
        System.out.println("Box.bytes " + box.hex());

        byte[] mine = {4, 5};
        System.out.println("same " + (BytesHostGlobal.same(mine) == mine));
        List<byte[]> parts = new ArrayList<>(List.of(new byte[] {6}, new byte[] {7}));
        BytesHostGlobal.keepAll(parts);
        parts.get(0)[0] = 0;
        parts.set(1, new byte[] {0});
        System.out.println("keepAll " + BytesHostGlobal.keptAllHex());
        Packet packet = new Packet(given);
        given[0] = 1;
        packet.getPayload()[0] = 0;
        System.out.println("Packet.payload " + hex(packet.getPayload()));
        BytesHostGlobal.feed(new Keeper());
        System.out.println("Sink " + BytesHostGlobal.heldHex());
    }
}

import typing

import temper_core

temper_core.init_simple_logging()
with temper_core.top_level_turn():
    import bytes_host  # noqa: F401  # pyright: ignore[reportUnusedImport]
temper_core.await_safe_to_exit()

from bytes_host import (  # noqa: E402
    Box,
    Packet,
    Sink,
    decoded,
    feed,
    held,
    held_hex,
    held_if,
    keep,
    keep_all,
    keep_maybe,
    kept_all_hex,
    same,
)

given = bytearray([1, 2, 3])
keep(typing.cast(bytes, given))
given[0] = 9
print("keep", held_hex())
keep_maybe(typing.cast(bytes, memoryview(given)))
given[1] = 9
print("keep_maybe", held_hex())
box = Box(typing.cast(bytes, given))
given[2] = 9
print("Box", box.hex())
print("held", type(held()).__name__, type(held_if(True)).__name__, held_if(False))
print("Box.bytes", type(box.bytes).__name__)

mine = b"\x04\x05"
print("same", same(mine) is mine)
valid = decoded(typing.cast(bytes, memoryview(b"hi")))
invalid = decoded(typing.cast(bytes, memoryview(b"hi\xff")))
print("decoded", ascii(valid), ascii(invalid))
parts = [typing.cast(bytes, bytearray([6])), typing.cast(bytes, bytearray([7]))]
keep_all(parts)
typing.cast(bytearray, parts[0])[0] = 0
print("keep_all", kept_all_hex())
packet = Packet(typing.cast(bytes, given))
given[0] = 1
print("Packet.payload", packet.payload.hex())


class Keeper(Sink):
    def take(self, data: bytes, /) -> None:
        self.data = data


keeper = Keeper()
feed(keeper)
print("Sink", type(keeper.data).__name__, held_hex())

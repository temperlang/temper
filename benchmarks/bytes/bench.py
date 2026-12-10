"""Times the generated `bytes` benchmarks against hand-written Python
doing the same work, for temper-be-py's `bytes_benchmarks` test, as
bench.mjs does for JavaScript: a warm-up run of each side that checks
both give the same value, then 9 rounds, alternating which side goes
first, and each side's median."""

import base64
import struct
import time
from collections.abc import Callable

import temper_core

with temper_core.top_level_turn():
    from bytesbench import (
        base64_round_trip,
        build_floats,
        build_records,
        decode_lossy,
        hex_round_trip,
        length_of,
        store_length,
        sum_i32_le,
        sum_u32_le,
        utf8_round_trips,
    )

ROUNDS = 9
SIZE = 1 << 20
RECORDS = SIZE // 7
F32S = SIZE // 4

source = bytes((i * 31 + 7) & 0xFF for i in range(SIZE))
text = "Temper é€\U0001f600 " * 4096
valid = ("Temper é€\U0001f600 " * 61680).encode()


def invalid_byte(i: int) -> int:
    """Every fourth byte 0xFF, which no UTF-8 has, so each is one U+FFFD
    in every decoder."""
    if i % 4 == 3:
        return 0xFF
    return 0x41 + i % 26


invalid = bytes(invalid_byte(i) for i in range(SIZE))

I32_LE = struct.Struct("<i")
U32_LE = struct.Struct("<I")
F32_LE = struct.Struct("<f")
U8_U16_BE = struct.Struct(">BH")


def hand_sum_i32_le(b: bytes) -> int:
    total = sum(v for (v,) in I32_LE.iter_unpack(b))
    return (total + 0x80000000) % 0x100000000 - 0x80000000


def hand_sum_u32_le(b: bytes) -> int:
    return sum(v for (v,) in U32_LE.iter_unpack(b))


def hand_build_records(count: int) -> bytes:
    out = bytearray()
    for i in range(count):
        out += U8_U16_BE.pack(i & 0xFF, i & 0xFFFF)
        out += I32_LE.pack(i)
    return bytes(out)


def hand_build_f32s(count: int) -> bytes:
    out = bytearray()
    for i in range(count):
        out += F32_LE.pack(i * 0.1)
    return bytes(out)


def hand_utf8_round_trips(s: str, times: int) -> int:
    total = 0
    for _ in range(times):
        back = s.encode().decode()
        total += len(back.encode())
    return total


type Work = Callable[[], object]

workloads: list[tuple[str, Work, Work]] = [
    ("typed reads, i32", lambda: sum_i32_le(source), lambda: hand_sum_i32_le(source)),
    ("typed reads, u32", lambda: sum_u32_le(source), lambda: hand_sum_u32_le(source)),
    ("an export that only reads 1 MiB", lambda: length_of(source), lambda: len(source)),
    ("an export that stores 1 MiB", lambda: store_length(source), lambda: len(source)),
    (
        "builder appends",
        lambda: len(build_records(RECORDS)),
        lambda: len(hand_build_records(RECORDS)),
    ),
    ("f32 appends", lambda: len(build_floats(F32S)), lambda: len(hand_build_f32s(F32S))),
    (
        "utf-8 round trips",
        lambda: utf8_round_trips(text, 64),
        lambda: hand_utf8_round_trips(text, 64),
    ),
    (
        "lossy decode, 1 MiB valid",
        lambda: decode_lossy(valid),
        lambda: valid.decode(errors="replace"),
    ),
    (
        "lossy decode, 1 MiB 25% invalid",
        lambda: decode_lossy(invalid),
        lambda: invalid.decode(errors="replace"),
    ),
    (
        "hex round trip, 1 MiB",
        lambda: hex_round_trip(source),
        lambda: len(bytes.fromhex(source.hex())),
    ),
    (
        "base64 round trip, 1 MiB",
        lambda: base64_round_trip(source),
        lambda: len(base64.b64decode(base64.b64encode(source))),
    ),
]


def timed(f: Work) -> tuple[float, object]:
    start = time.perf_counter()
    value = f()
    return (time.perf_counter() - start) * 1000, value


def median(xs: list[float]) -> float:
    return sorted(xs)[len(xs) // 2]


def main() -> None:
    for name, temper, hand in workloads:
        _, a = timed(temper)
        _, b = timed(hand)
        if a != b:
            raise AssertionError(f"{name}: Temper gave {a!r:.80}, hand-written {b!r:.80}")
        temper_times: list[float] = []
        hand_times: list[float] = []
        for n in range(ROUNDS):
            if n % 2 == 0:
                temper_times.append(timed(temper)[0])
                hand_times.append(timed(hand)[0])
            else:
                hand_times.append(timed(hand)[0])
                temper_times.append(timed(temper)[0])
        t = median(temper_times)
        h = median(hand_times)
        print(f"{name}: temper ms {' '.join(f'{x:.2f}' for x in temper_times)}")
        print(f"{name}: hand ms {' '.join(f'{x:.2f}' for x in hand_times)}")
        print(f"{name}: median temper {t:.2f} hand {h:.2f} ratio {t / h:.2f}")


main()

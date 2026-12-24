#!/usr/bin/env python3
"""Write sample.bin, the 4096-byte file binvis.xtl reads: a made-up
file format with the kinds of regions real files have, one after
another, so each looks different in the byte map. Deterministic (no
clock, no library whose output could change); run it again to remake
the committed file:

    python3 demos/binvis/make-sample.py demos/binvis/sample.bin
"""

import struct
import sys

TEXT = (
    "BINVIS SAMPLE FILE\n"
    "==================\n\n"
    "Every file is a list of bytes, numbers from 0 to 255. A text file\n"
    "keeps to the printable ASCII range, 32 to 126, with a newline (10)\n"
    "at the end of each line. A program, an image or an archive uses the\n"
    "whole range. Drawing one pixel per byte, colored by the kind of\n"
    "byte, makes the structure of a file visible at a glance: text is\n"
    "blue, runs of zeros are black, control characters are green and\n"
    "bytes with the high bit set are red.\n\n"
    "The entropy of a window of bytes says how unpredictable they are:\n"
    "0 bits for a run of one value, up to 8 bits a byte for data that\n"
    "looks random, such as compressed or encrypted data.\n"
)

GREEK = (
    "Unicode text in UTF-8: every character outside ASCII takes two or\n"
    "more bytes, each with the high bit set. "
    "\u03b1\u03b2\u03b3\u03b4\u03b5 \u03ba\u03b1\u03b9 "
    "\u00e9t\u00e9, na\u00efve caf\u00e9, \u00fcber, "
    "\u65e5\u672c\u8a9e, \u2192 \u2264 \u221e.\n"
)


def fill(data: bytes, size: int) -> bytes:
    """data repeated (or cut) to exactly size bytes."""
    return (data * (size // len(data) + 1))[:size]


def xorshift(count: int, seed: int = 2463534242) -> bytes:
    """count bytes from Marsaglia's 32-bit xorshift: noise, as
    compressed or encrypted data looks."""
    x, out = seed, bytearray()
    for _ in range(count):
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        out.append(x & 0xFF)
    return bytes(out)


def sample() -> bytes:
    header = b"XBIN" + struct.pack("<HHII", 1, 6, 4096, 64)  # magic, version, regions, size, offset
    parts = [
        fill(header + bytes(64 - len(header)), 64),          # 0: a header, then zero padding
        fill(TEXT.encode("ascii"), 960),                      # 64: ASCII text
        bytes(512),                                           # 1024: zeros
        b"".join(struct.pack("<I", i * i) for i in range(128)),  # 1536: a table of 32-bit ints
        xorshift(1024),                                       # 2048: noise
        fill(GREEK.encode("utf-8"), 512),                     # 3072: UTF-8 text
        bytes(range(256)) * 2,                                # 3584: every byte value, twice
    ]
    data = b"".join(parts)
    assert len(data) == 4096, len(data)
    return data


if __name__ == "__main__":
    with open(sys.argv[1] if len(sys.argv) > 1 else "sample.bin", "wb") as f:
        f.write(sample())

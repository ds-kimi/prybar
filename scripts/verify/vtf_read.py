"""Reads VTF files with srctools, an independent reader, and prints what it sees.

usage: vtf_read.py <file.vtf>...   (needs `pip install srctools`, e.g. in a venv)
Per file: size, version, format, flags, mip count, then one line per mip with
its size and a SHA-256 of the decoded RGBA, so prybar's own decode can be
compared byte for byte (`prybar --json texture` writes the same pixels).
"""
import hashlib
import sys

from srctools.vtf import VTF


def describe(path):
    with open(path, "rb") as f:
        vtf = VTF.read(f)
        vtf.load()
    print(f"{path}: {vtf.width}x{vtf.height} 7.{vtf.version[1]} {vtf.format.name} "
          f"flags=0x{vtf.flags.value:x} mips={vtf.mipmap_count}")
    for level in range(vtf.mipmap_count):
        frame = vtf.get(mipmap=level)
        frame.load()
        digest = hashlib.sha256(bytes(frame._data)).hexdigest()[:16]
        print(f"  mip {level}: {frame.width}x{frame.height} rgba-sha256={digest}")


for p in sys.argv[1:]:
    describe(p)

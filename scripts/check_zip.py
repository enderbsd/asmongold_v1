"""Fail unless the release ZIP meets both rule sets it ships under.

The jam: joinaigamejam.com/#/rules, "Prepare a build for review".
itch.io HTML5, because the same ZIP is the itch.io page's browser game: itch.io/docs/creators/html5.
If the game moves to a Windows download, the itch.io HTML5 limits go.
"""

import hashlib
import sys
import zipfile
from pathlib import Path

JAM = "jam"
ITCH = "itch.io HTML5"
MIB = 1 << 20
MB = 10**6  # itch.io states its limits in MB; read as decimal, the stricter reading.
ALLOWED_METHODS = {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}
ARCHIVE_SUFFIXES = {".zip", ".rar", ".7z", ".tar", ".gz", ".tgz", ".bz2", ".xz", ".zst", ".cab", ".jar"}
UTF8_FLAG = 0x800


def human(n: int) -> str:
    return f"{n / MIB:.2f} MiB"


def main(path: Path) -> int:
    with zipfile.ZipFile(path) as zf:
        infos = zf.infolist()
        bad_crc = zf.testzip()
    files = [i for i in infos if not i.is_dir()]
    largest = max(files, key=lambda i: i.file_size)

    # (what, used, limit, rule set, format)
    budgets = [
        ("compressed", path.stat().st_size, 512 * MIB, JAM, human),
        ("unpacked", sum(i.file_size for i in files), 2048 * MIB, JAM, human),
        ("unpacked", sum(i.file_size for i in files), 500 * MB, ITCH, human),
        ("largest file", largest.file_size, 512 * MIB, JAM, human),
        ("largest file", largest.file_size, 200 * MB, ITCH, human),
        ("entries", len(infos), 10_000, JAM, str),
        ("files", len(files), 1_000, ITCH, str),
        ("longest path", max(len(i.filename) for i in infos), 240, ITCH, str),
    ]

    errors = []
    print(f"{path}")
    for what, used, limit, rules, fmt in budgets:
        print(f"  {what:<13} {fmt(used):>11} of {fmt(limit):>12}  {used / limit:6.1%}  {rules}")
        if used > limit:
            errors.append(f"{what} {fmt(used)} is over the {rules} limit of {fmt(limit)}")

    if "index.html" not in {i.filename for i in infos}:
        errors.append(f"no index.html at the root ({ITCH})")
    if bad_crc:
        errors.append(f"{bad_crc}: CRC mismatch")
    for i in infos:
        if i.compress_type not in ALLOWED_METHODS:
            errors.append(f"{i.filename}: compression method {i.compress_type}, not stored or deflate ({JAM})")
        if i.flag_bits & 0x1:
            errors.append(f"{i.filename}: encrypted ({JAM})")
        if Path(i.filename).suffix.lower() in ARCHIVE_SUFFIXES:
            errors.append(f"{i.filename}: an archive inside the archive ({JAM})")
        if not i.filename.isascii() and not i.flag_bits & UTF8_FLAG:
            errors.append(f"{i.filename}: name not marked UTF-8 ({ITCH})")

    print(f"  sha256 {hashlib.sha256(path.read_bytes()).hexdigest()}")
    for e in errors:
        print(f"FAIL {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))

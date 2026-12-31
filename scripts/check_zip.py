"""Fail unless a ZIP meets the jam's upload rules (joinaigamejam.com/#/rules, "Prepare a build for review")."""

import hashlib
import sys
import zipfile
from pathlib import Path

MIB = 1 << 20
MAX_ZIP = 512 * MIB
MAX_ENTRIES = 10_000
MAX_FILE = 512 * MIB
MAX_UNPACKED = 2048 * MIB
ALLOWED_METHODS = {zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED}
ARCHIVE_SUFFIXES = {".zip", ".rar", ".7z", ".tar", ".gz", ".tgz", ".bz2", ".xz", ".zst", ".cab", ".jar"}


def main(path: Path) -> int:
    errors = []
    size = path.stat().st_size
    if size > MAX_ZIP:
        errors.append(f"zip is {size / MIB:.1f} MiB, over {MAX_ZIP // MIB} MiB")

    with zipfile.ZipFile(path) as zf:
        infos = zf.infolist()
        if len(infos) > MAX_ENTRIES:
            errors.append(f"{len(infos)} entries, over {MAX_ENTRIES}")
        unpacked = sum(i.file_size for i in infos)
        if unpacked > MAX_UNPACKED:
            errors.append(f"{unpacked / MIB:.1f} MiB unpacked, over {MAX_UNPACKED // MIB} MiB")
        if "index.html" not in {i.filename for i in infos}:
            errors.append("no index.html at the root, so itch.io cannot play it in the browser")
        for i in infos:
            if i.file_size > MAX_FILE:
                errors.append(f"{i.filename}: {i.file_size / MIB:.1f} MiB, over {MAX_FILE // MIB} MiB")
            if i.compress_type not in ALLOWED_METHODS:
                errors.append(f"{i.filename}: compression method {i.compress_type}, not stored or deflate")
            if i.flag_bits & 0x1:
                errors.append(f"{i.filename}: encrypted")
            if Path(i.filename).suffix.lower() in ARCHIVE_SUFFIXES:
                errors.append(f"{i.filename}: an archive inside the archive")
        bad = zf.testzip()
        if bad:
            errors.append(f"{bad}: CRC mismatch")

    sha = hashlib.sha256(path.read_bytes()).hexdigest()
    print(f"{path}: {size / MIB:.2f} MiB, {len(infos)} entries, {unpacked / MIB:.2f} MiB unpacked")
    print(f"sha256 {sha}")
    for e in errors:
        print(f"FAIL {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])))

"""Fetch a pinned public engine release, verify SHA-256 and stage it safely."""

import argparse
from pathlib import Path, PurePosixPath
import posixpath
import tarfile
import tempfile
import urllib.request

from cef_artifact import ROOT, digest, load_release_pin, validate

PREFIX = "superfik-cef-macos-arm64"


def unpack(archive, destination, checksum, expected_provenance=None):
    if digest(archive) != checksum:
        raise ValueError("engine archive checksum mismatch")
    if destination.exists():
        raise ValueError("engine destination already exists")
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temporary:
        with tarfile.open(archive, "r:gz") as source:
            members = source.getmembers()
            # macOS commonly uses case-insensitive volumes. Reject aliases
            # consistently, even when checking an archive on another platform.
            links = {PurePosixPath(item.name).as_posix().casefold()
                     for item in members if item.issym()}
            regular = {item.name for item in members if item.isfile()}
            seen = set()
            if sum(item.size for item in members) > 8 * 1024**3:
                raise ValueError("engine archive exceeds unpacked size limit")
            for item in members:
                path = PurePosixPath(item.name)
                if path.as_posix().casefold() in seen:
                    raise ValueError("duplicate engine archive path")
                seen.add(path.as_posix().casefold())
                if path.is_absolute() or '..' in path.parts or not path.parts or path.parts[0] != PREFIX:
                    raise ValueError("engine archive path escapes its root")
                if any(parent.as_posix().casefold() in links for parent in path.parents):
                    raise ValueError("engine archive writes through a symlink")
                if not (item.isfile() or item.isdir() or item.issym() or item.islnk()):
                    raise ValueError("unsupported engine archive entry")
                if item.issym() or item.islnk():
                    if item.islnk() and item.linkname not in regular:
                        raise ValueError("engine hardlink must target a regular archive file")
                    target = item.linkname if item.islnk() else posixpath.join(str(path.parent), item.linkname)
                    target = PurePosixPath(posixpath.normpath(target))
                    if target.is_absolute() or not target.parts or target.parts[0] != PREFIX:
                        raise ValueError("engine archive link escapes its root")
                    if item.islnk() and any(parent.as_posix().casefold() in links for parent in target.parents):
                        raise ValueError("engine archive hardlink traverses a symlink")
            # All entries and link parents were checked; staging is a fresh
            # directory. Retain framework symlinks, including Versions/Current.
            source.extractall(temporary, members=members)
        engine = Path(temporary) / PREFIX
        validate(engine, expected_provenance)
        engine.rename(destination)
    return destination.resolve()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--lock", type=Path, default=ROOT / "native/cef/release.lock.json")
    parser.add_argument("--archive", type=Path, help="Use a local candidate archive with the same pinned checksum")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    pin = load_release_pin(args.lock)
    output = (args.output or ROOT / "target/browser-engine" / pin["tag"]).resolve()
    receipt = output.parent / (output.name + ".sha256")
    if output.exists():
        if not receipt.is_file() or receipt.read_text().strip() != pin["sha256"]:
            raise ValueError("cached engine has no matching checksum receipt")
        print(validate(output, pin["provenance_sha256"]))
        return
    with tempfile.TemporaryDirectory() as temporary:
        archive = args.archive
        if archive is None:
            archive = Path(temporary) / "engine.tar.gz"
            url = f"https://github.com/{pin['repository']}/releases/download/{pin['tag']}/{pin['asset']}"
            with urllib.request.urlopen(url, timeout=60) as response, archive.open("wb") as target:
                total = 0
                while True:
                    chunk = response.read(1024 * 1024)
                    if not chunk:
                        break
                    total += len(chunk)
                    if total >= 2 * 1024**3:
                        raise ValueError("engine download exceeds size limit")
                    target.write(chunk)
        installed = unpack(archive, output, pin["sha256"], pin["provenance_sha256"])
        receipt.write_text(pin["sha256"] + "\n")
        print(installed)


if __name__ == "__main__":
    main()

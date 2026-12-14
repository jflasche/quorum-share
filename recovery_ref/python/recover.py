#!/usr/bin/env python3
"""quorum-share recover.py: reference implementation of the recovery.

Puts the secret together from share files (FORMAT.md, sections 3 to 5).
Needs only Python 3 and its standard library.

Usage:
    python3 recover.py SHAREFILE [SHAREFILE ...]
    python3 recover.py -o OUTFILE SHAREFILE [SHAREFILE ...]

Without -o the secret is printed as text (it must be valid UTF-8).
With -o the secret is written to OUTFILE (use this for binary secrets).

Setzt das Secret aus Share-Dateien zusammen (FORMAT.de.md, Abschnitte 3 bis 5).
Braucht nur Python 3 und seine Standardbibliothek. Ohne -o wird das Secret als
Text ausgegeben (gültiges UTF-8), mit -o in die Datei OUTFILE geschrieben.
"""
import argparse
import base64
import binascii
import re
import sys
from collections import defaultdict

SUPPORTED_VERSION = "1"
UUID = re.compile(r"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$", re.I)


class RecoverError(Exception):
    pass


def parse(path):
    """Section 3: read one share file. Returns a dict."""
    try:
        with open(path, encoding="utf-8-sig") as f:      # -sig: ignore a BOM
            lines = [line.strip() for line in f.read().splitlines()]
    except (OSError, UnicodeDecodeError) as e:
        raise RecoverError(f"{path}: cannot be read ({e})")
    lines = [line for line in lines if line]              # empty lines are ignored

    def bad(why):
        return RecoverError(f"{path}: not a valid share file ({why})")

    # The very first line must be the format version.
    if not lines or lines[0].split(":")[0].strip() != "format_version":
        raise bad("first line must be format_version")
    version = lines[0].partition(":")[2].strip()
    if version != SUPPORTED_VERSION:
        raise RecoverError(f"{path}: unknown format version '{version}'")

    header, shares = {}, []
    for line in lines[1:]:
        fields = [x.strip() for x in line.split(":")]
        if len(fields) == 2:                              # header line
            header[fields[0]] = fields[1]
        elif len(fields) == 3:                            # share line
            share_id, set_id, data = fields
            if not (UUID.match(share_id) and UUID.match(set_id)):
                raise bad("invalid identifier in a share line")
            try:
                raw = base64.b64decode(data, validate=True)
            except binascii.Error:
                raise bad("share data is not valid Base64")
            shares.append((share_id.lower(), set_id.lower(), raw))
        else:
            raise bad(f"cannot parse line '{line[:20]}...'")

    for key in ("share_file_id", "secret_id"):
        if not UUID.match(header.get(key, "")):
            raise bad(f"missing or invalid {key}")
    if not header.get("threshold", "").isdigit() or int(header["threshold"]) < 1:
        raise bad("missing or invalid threshold")
    if not shares:
        raise bad("no shares")
    if len({len(s[2]) for s in shares}) != 1:
        raise bad("shares have different lengths")
    if len({s[1] for s in shares}) != len(shares):
        raise bad("a share_set_id occurs twice")

    return {
        "path": path,
        "share_file_id": header["share_file_id"].lower(),
        "secret_id": header["secret_id"].lower(),
        "threshold": int(header["threshold"]),
        "shares": shares,
    }


def combine(files):
    """Sections 4 and 5: validate, then XOR a complete share set. Returns bytes."""
    first = files[0]
    if any(f["secret_id"] != first["secret_id"] or f["threshold"] != first["threshold"]
           for f in files):
        raise RecoverError("Share files do not belong together")
    if len({f["share_file_id"] for f in files}) != len(files):
        raise RecoverError("Duplicate share file")

    length = len(first["shares"][0][2])
    sets = defaultdict(dict)                              # share_set_id -> {share_id: bytes}
    for f in files:
        for share_id, set_id, data in f["shares"]:
            if len(data) != length:
                raise RecoverError("Share files do not belong together")
            if sets[set_id].get(share_id, data) != data:
                raise RecoverError(f"Share {share_id} occurs twice with different content")
            sets[set_id][share_id] = data

    secrets = []                                          # one result per complete share set
    for set_id, members in sets.items():
        if len(members) == first["threshold"]:            # complete: exactly t shares
            secret = bytearray(length)
            for data in members.values():
                for i, byte in enumerate(data):
                    secret[i] ^= byte
            secrets.append(bytes(secret))
    if not secrets:
        raise RecoverError("Not enough share files")
    if len(set(secrets)) > 1:                             # all sets must agree
        raise RecoverError("Share files contradict each other (a file may be damaged)")
    return secrets[0]


def main():
    ap = argparse.ArgumentParser(description="Put the secret together from share files.")
    ap.add_argument("sharefiles", nargs="+", metavar="SHAREFILE")
    ap.add_argument("-o", "--output", metavar="OUTFILE",
                    help="write the secret to this file instead of printing it as text")
    args = ap.parse_args()
    try:
        files = [parse(p) for p in args.sharefiles]
        secret = combine(files)
        if args.output:
            with open(args.output, "wb") as f:
                f.write(secret)
        else:
            try:
                text = secret.decode("utf-8")
            except UnicodeDecodeError:
                raise RecoverError("The secret is not valid UTF-8 text. Use -o OUTFILE")
            print(text)
    except RecoverError as e:
        sys.exit(f"Error: {e}")
    print(f"secret_id: {files[0]['secret_id']}", file=sys.stderr)


if __name__ == "__main__":
    main()

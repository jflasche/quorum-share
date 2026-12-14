# File Format Specification

This document describes all data formats and algorithms of the Digital
Emergency Folder in enough detail that the recovery can be reimplemented
independently of the original tools, in any programming language.
Terms are defined in [GLOSSARY.md](GLOSSARY.md).

The key words MUST, SHOULD and MAY are used as in RFC 2119.

## 1. Overview

| Artifact          | Description                                            |
|-------------------|--------------------------------------------------------|
| Secret            | Any byte string (a text or a binary file), used as the password of the encryption tool |
| Share             | Byte string of the same length as the secret           |
| Share set         | `t` shares whose XOR equals the secret                 |
| Share file        | Plain text file containing all shares of one participant    |
| Encrypted folder  | The emergency folder, encrypted with the secret by an external encryption tool |

## 2. Secret Sharing Scheme

### 2.1 Parameters

- `n`: number of participants
- `t`: threshold, the minimum number of participants required (`2 <= t <= n`)
- `S`: the secret, a byte string of any length: the bytes of a binary file,
  or the UTF-8 bytes of a text (for example a password)

All shares MUST have exactly the same length as `S`. Implementations MUST NOT
assume a fixed length. The share length therefore reveals the length of the
secret.

### 2.2 Share sets

For every combination of `t` participants out of `n` one share set is created.
The number of share sets is:

```
N = n! / (t! * (n - t)!)
```

Each participant belongs to `C(n-1, t-1)` share sets and therefore receives that
many shares.

### 2.3 Generation of a share set

For each share set, independently of all other sets:

1. Draw `t - 1` shares `S_1 ... S_(t-1)` from a cryptographically secure
   random number generator (operating system CSPRNG). Each has the length
   of `S`.
2. Compute the last share:

```
S_t = S xor S_1 xor S_2 xor ... xor S_(t-1)
```

3. Assign one share to each of the `t` participants of the combination. The
   order of the assignment does not matter, since XOR is commutative.
4. Assign a new `share_set_id` (UUIDv4) to the set and a new `share_id`
   (UUIDv4) to each share.

Consequently:

```
S = S_1 xor S_2 xor ... xor S_t
```

Random shares MUST NOT be reused between share sets.

### 2.4 Security properties

- A group of at least `t` participants always holds all `t` shares of at least
  one set: the set that belongs to any `t` participants of the group.
- A group of fewer than `t` participants never holds a complete set. Every
  incomplete set consists of uniformly distributed random values that are
  independent of `S`. Because all sets are generated independently,
  combining incomplete sets of different sets reveals nothing about `S`.
- The security relies on the quality of the random number generator and on
  the independent generation of all random shares.

### 2.5 Worked example (n = 3, t = 2)

The secret is only 4 bytes here for readability. Real secrets can have any
length.

```
S = A1 B2 C3 D4
```

There are `C(3, 2) = 3` share sets:

| Set | Participants | Share 1       | Share 2 (= S xor Share 1) |
|-----|---------|---------------|----------------------------|
| A   | 1, 2    | 0F 1E 2D 3C   | AE AC EE E8                |
| B   | 1, 3    | 5A 5A 5A 5A   | FB E8 99 8E                |
| C   | 2, 3    | 01 02 03 04   | A0 B0 C0 D0                |

Each participant holds `C(2, 1) = 2` shares:

| Participant | Shares                                |
|--------|---------------------------------------|
| 1      | A: `0F 1E 2D 3C`, B: `5A 5A 5A 5A`   |
| 2      | A: `AE AC EE E8`, C: `01 02 03 04`    |
| 3      | B: `FB E8 99 8E`, C: `A0 B0 C0 D0`    |

Participants 1 and 2 share set A and compute `0F 1E 2D 3C xor AE AC EE E8 =
A1 B2 C3 D4`. Participant 1 alone cannot complete any set.

In the share files, share data is stored as Base64 of these bytes (see 3.4).
Base64 is used only to store the shares; the secret itself has no encoding.

## 3. Share File

Each participant receives one share file. It is a plain text file.

### 3.1 General rules

- Encoding: UTF-8.
- The file is line oriented. Lines end with LF (`\n`); CRLF (`\r\n`) MUST
  also be accepted.
- Every line is a sequence of fields separated by a colon (`:`).
- Empty lines are ignored.

### 3.2 Structure

The file consists of two parts, in this order:

1. the header (4 lines)
2. the shares (one line per share)

Example (the share file of participant 1 of the worked example in 2.5):

```
format_version:1
share_file_id:77e7b811-e9ae-4f60-a113-3b05d5424263
secret_id:6d459b0b-29cd-4678-95b7-843cf4b9f1ef
threshold:2
c3a1e5f7-2b84-4d96-a0c1-8e5f3b7d9a21:4e8f1a2b-6c3d-4f50-9a7e-2b1c8d5f3e60:Dx4tPA==
d7b2f6a8-3c95-4ea7-b1d2-9f6a4c8e0b32:b5d2c7e9-1a48-4c36-8f0b-7e3a9d1c4f25:WlpaWg==
```

The two shares correspond to share set A (`0F 1E 2D 3C`) and share set B
(`5A 5A 5A 5A`) of the worked example.

### 3.3 Header

The header consists of four lines of the form `key:value`.

| Key             | Value                                                              |
|-----------------|--------------------------------------------------------------------|
| `format_version` | Integer: version of this file format. Currently `1`.              |
| `share_file_id` | UUIDv4 identifying this share file (and thereby its participant)        |
| `secret_id`     | UUIDv4 identifying the secret all shares belong to                 |
| `threshold`     | Integer `t`: number of participants required for reconstruction         |

All identifiers are UUIDv4 in their canonical text form (lowercase,
hyphenated, 36 characters).

`format_version` MUST be the very first line of the file, before any other
header line. Writers MUST write the header lines in the order of the table
above. A reader MUST reject a file whose first line is not `format_version`,
and a file whose version it does not know (see section 9), instead of trying
to interpret it.

The share file contains no information about the other participants. A lost or
stolen file therefore reveals nothing about who else holds a share. If the
participants should be able to find each other in an emergency, they can be
listed manually in the accompanying README (see `templates/README.txt`).

### 3.4 Share lines

Every remaining non-empty line is a share line with exactly three fields:

```
<share_id>:<share_set_id>:<data>
```

| Field          | Description                                                     |
|----------------|-----------------------------------------------------------------|
| `share_id`     | UUIDv4 uniquely identifying this single share                   |
| `share_set_id` | UUIDv4 identifying the share set this share belongs to          |
| `data`         | The share bytes, Base64 encoded                                 |

`data` uses the standard Base64 alphabet of RFC 4648 section 4 with padding
(`A-Z a-z 0-9 + /` and `=`), which contains no colon. The decoded length
MUST equal the length of the secret.

- `share_set_id` identifies a share set. Shares with the same
  `share_set_id` belong together and are combined to obtain the secret.
- `share_id` identifies a single share. It is used to detect that the same
  share was loaded more than once.

The relation between participants and share sets is **not** stored in a separate
mapping. It is derived exclusively from the share files: a participant belongs
to a share set if their file contains a share with that `share_set_id`.

## 4. Recovery Algorithm

Input: a collection of share files. Output: the secret `S`.

1. Parse all files according to section 3. Reject files that cannot be
   parsed.
2. Validate (see section 5).
3. Group all shares of all files by `share_set_id`. Within a group, ignore
   duplicates (same `share_id`).
4. A group is **complete** if it contains exactly `t` distinct shares
   (distinct `share_id`).
5. Pick any complete group and compute the XOR of the decoded `data` of its
   shares, byte by byte. The result is `S`.
6. Use `S`, written as text (see section 6), as the password of the
   encryption tool to decrypt the encrypted folder. If decryption fails,
   try another complete share set or report which share files may be
   damaged.

Shares of different share sets MUST NOT be XORed together, even if they
belong to the same secret.

If no group is complete, report that not enough share files are present.

## 5. Validation Rules

Before reconstruction an implementation SHOULD check:

- The first line of every file is `format_version` and the version is known.
- All files have the same `secret_id` and `threshold`.
- No two loaded files have the same `share_file_id` (the same file loaded
  twice).
- No `share_id` appears twice with different content.
- No `share_set_id` appears twice within one file.
- Each `data` is valid Base64 and all shares have the same length.
- All files contain the same number of shares. If `n` is known, that number
  equals `C(n-1, t-1)`.

On inconsistency, the implementation SHOULD stop and report the conflict instead of
silently choosing one of the conflicting values.

These checks detect accidental damage and mix-ups, not deliberate
manipulation. A manipulated share leads to a wrong secret; this is detected
when the encrypted folder cannot be decrypted with the reconstructed
secret.

## 6. Encrypted Folder

The tools of this project do **not** pack or encrypt the emergency
folder. They only split the secret into shares and reconstruct the secret
from share files. The emergency folder is encrypted with an external
encryption tool, using the secret as password. Which tool is used is up to
you. The following is a suggestion, not a requirement.

### 6.1 Suggestion: 7-Zip

7-Zip (7z format) is free and open source, its format is publicly
documented, and files can be opened with 7-Zip on many systems and with
other programs that read the 7z format. It supports AES-256 encryption.

Example (check the options against your version of 7-Zip):

```
7z a -t7z -mhe=on emergency-folder.7z <folder>
```

- `-mhe=on` also encrypts the file names inside the file.
- With `-p` (without a password) 7-Zip asks for the password
  interactively, so the secret does not end up in the command history or
  in the process list. Entering or pasting the secret when asked is
  preferable to writing it on the command line.
- The secret is entered as the password.

### 6.2 The secret and the encryption tool

A secret can be any text (for example a password) or the bytes of any
file. A text is used as UTF-8 bytes. When recovering, `recover.html` shows
the secret as text if it is valid UTF-8, and always offers to save it as a
file (sensible for binary secrets).

7-Zip, like most encryption tools, expects a password as text. For such
tools use a text secret, ideally a long random password (for example from a
password manager). A binary secret is only useful for tools that accept a
key file.

### 6.3 Several versions

Several versions of the encrypted folder can exist at the same time: the
copy on every USB drive and updated versions in other locations. To match
an encrypted folder with share files, it is recommended to put the first 8
characters of the `secret_id` in the file name, for example
`emergency-folder-6d459b0b.7z`.

Whether an updated encrypted folder can be opened with existing share files
depends on the secret: if the same secret is used again, the existing share
files stay valid. If a new secret is generated, new share files are
required.

### 6.4 Long-term recovery

Keep a copy of the installer of the encryption tool (and a note of its
version) together with the recovery page, so that decryption is possible
even if the tool is no longer easy to obtain.

## 7. Reference Implementation of the Recovery

The file [recover.py](recovery_ref/python/recover.py) is the reference implementation of the
recovery. It uses only Python 3 and its standard library, and it is short
enough to be read and checked in a few minutes. It follows sections 3 to 5
(including all validation rules, except the number of shares per file),
prints the secret as text, or writes it to a file with `-o`:

```
python3 recovery_ref/python/recover.py sharefile.1.txt sharefile.3.txt sharefile.4.txt
python3 recovery_ref/python/recover.py -o secret.bin sharefile.1.txt sharefile.3.txt
```

A second, independent reference implementation is
[recover.rs](recovery_ref/rust/recover.rs). It is written in Rust, uses only the
standard library and consists of a single file, so `rustc` is enough to build it
(no Cargo project needed). It applies the validation rules of `recover.py` (except the UUID format check)
and prints the secret as text (with the `secret_id` on stderr). It has no `-o`
option, so a binary secret is refused with a message:

```
rustc -O recovery_ref/rust/recover.rs -o recover
./recover sharefile.1.txt sharefile.3.txt sharefile.4.txt
```

This repository contains further implementations: [split.html](split.html)
(creating share files) and [recover.html](recover.html) (reconstructing the
secret). Each is a single HTML file with plain JavaScript that runs in any
web browser, without network access. `split.html` takes its randomness from
`crypto.getRandomValues` and tests its own output before offering it for
download. `recover.html` is the standard recovery tool for participants. It
performs the checks of section 5 (except the number of shares per file). Like
`recover.py` and `recover.rs`, it was tested against the worked example in section 2.5.

## 8. Test Vectors

The worked example in section 2.5 serves as a test vector for the secret
sharing. An implementation MUST reproduce `A1 B2 C3 D4` from any pair of
participants. The encryption of the folder is done by an external tool and is not part
of this specification, so it has no test vectors here.

## 9. Versioning

The first line of every share file is `format_version:<number>` (see 3.3).
The current version is `1`; it is the version described by this document.

- Every change of the file format increases the version number.
- Implementations MUST reject share files with a version they do not know,
  instead of guessing.
- Old versions of this specification are kept alongside the data, so that
  share files of an old version can still be read and reconstructed years
  later.

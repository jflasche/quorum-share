# Glossary

These terms are used in all documents of this project. Every term has
exactly one meaning. When in doubt, use the term exactly as written here.
German version: [GLOSSARY.de.md](docs_de/GLOSSARY.de.md).

## Core terms

| Term | Meaning | Field in the share file |
|---|---|---|
| **participant** | A person who receives a USB drive with a share file. | (none) |
| **secret** | The value that is split among the participants: a text (for example a password) or the bytes of any file. It is used as the password of the encryption tool. | `secret_id` |
| **share set** | A set of exactly `t` shares whose XOR is the secret. One share set exists for every combination of `t` participants. | `share_set_id` |
| **share** | A single value, as long as the secret. Each share belongs to exactly one share set. A share is one line of a share file. | `share_id` |
| **share file** | The file of one participant. It contains all shares of that participant. | `share_file_id` |

How they fit together: the secret is split into share sets. Each share set
consists of `t` shares. Each share goes to one participant, and every
participant receives all of their shares in one share file.

With `n` participants and threshold `t` there are `C(n, t)` share sets, and
each participant holds `C(n-1, t-1)` shares.

## Related terms

| Term | Meaning |
|---|---|
| **emergency folder** | The collected information (documents, notes), before it is encrypted. |
| **encrypted folder** | The single file that contains the emergency folder, encrypted with the secret by an encryption tool. Example: `emergency-folder.7z`. |
| **encryption tool** | The external program that encrypts and decrypts the emergency folder. 7-Zip is suggested, but not required. |
| **split page** | The file `split.html`. It opens in a web browser, works offline and splits the secret into share files. It is used by the person who creates the emergency folder. |
| **recovery page** | The file `recover.html`. It opens in a web browser, works offline and reconstructs the secret from share files. This is the standard way for participants. |
| **threshold `t`** | The number of participants needed to reconstruct the secret. |
| **`n`** | The total number of participants. |
| **USB drive** | The medium on which a participant receives their share file and documents. |

## Verbs

| Verb            | Meaning                                                                      |
|-----------------|------------------------------------------------------------------------------|
| **split**       | Divide the secret into share sets and shares (when creating, split page).   |
| **reconstruct** | Obtain the secret from share files (recovery page).                       |
| **decrypt**     | Open the encrypted folder with the secret (encryption tool).                 |
| **recover**     | The whole process: reconstruct the secret, then decrypt the encrypted folder.|

## Rules

1. "Share" always means the single value. Never the file, and never what a
   participant "owns". A participant owns a share file.
2. A share file belongs to one participant but does not identify them. It
   contains no names.
3. Documents for non-technical readers use the same terms. The first time a
   term appears, it is explained in brackets, for example "share file (the
   file with your part of the secret)".
4. Messages of the split page and the recovery page use the same terms, for example "Not enough
   share files".

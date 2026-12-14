# Digital Emergency Folder

A small tool to make important personal information available to the people
closest to me if something happens to me, without giving any single person
access to it in the meantime.

Terms are defined in [GLOSSARY.md](GLOSSARY.md). German version:
[README.de.md](docs_de/README.de.md).

## Motivation

Over the course of a life, a lot of information piles up that suddenly
becomes important when I am no longer able to provide it myself:

- details of life insurance policies
- bank accounts and other financial information
- insurance policies, contracts and ongoing obligations
- subscriptions and online accounts
- important contacts
- the location of important documents
- personal notes and instructions for my family

Much of this is either hard to find or known only to me. In an emergency,
my family would have to search, guess and call around, at the worst possible
time.

The obvious solution is to write everything down in one place. But such a
document is exactly the kind of thing that should not lie around openly. It
contains sensitive data, and I do not want any single person, whether a
family member, a friend or a thief, to be able to read it on their own.

This project is my answer to that problem:

1. All information is collected in one **encrypted folder**.
2. The key is split into **shares** and handed to several trusted people.
3. Only when **enough of them come together** can the folder be opened.

Ultimately, this is about peace of mind. I want the people I care about to
be spared unnecessary difficulties in an already difficult situation.

## The Idea in Short

- The emergency folder is encrypted with a secret (recommended: a long random password), using
  an external encryption tool of your choice (suggestion: 7-Zip). The tools
  of this project only split and reconstruct the secret; they do not pack or
  encrypt anything.
- The secret is split among `n` participants using a
  `(t, n)` threshold scheme.
- Any group of **at least `t`** participants can reconstruct the secret.
- Any group of **fewer than `t`** participants learns nothing about it.
- The encrypted folder can be stored and backed up freely in several places;
  it is useless without the secret.

## Secret Sharing Scheme

This project does **not** use Shamir's Secret Sharing. It uses a simple
combinatorial scheme based on XOR:

1. For every combination of `t` participants out of `n`, one **share set** is
   created. There are `C(n, t)` share sets.
2. Each share set is generated independently:
   `t - 1` shares are drawn from a cryptographically secure random number
   generator, and the last share is the secret XORed with all the others.
3. Each participant receives one share from every share set they belong to,
   all together in one **share file**.

Recovery needs nothing but XOR: any `t` participants hold all `t` shares of one
common set, and XORing them yields the secret.

Because every set is generated independently and needs all of its `t`
shares, a group of fewer than `t` participants never holds a complete set. Each
incomplete set is a uniformly random value. Combining incomplete sets from
different participants does not help, since the sets are independent. This is
information-theoretic security, assuming a secure random number generator.

The reason for choosing this scheme is **long-term recoverability**: the
recovery step is so simple that anyone can reimplement it in any programming
language in a few lines, even if these tools no longer exist. See
[FORMAT.md](FORMAT.md).

### Example: 3 of 5

| Property                | Value |
|-------------------------|-------|
| Participants `n`             | 5     |
| Threshold `t`           | 3     |
| Share sets `C(5, 3)`    | 10    |
| Shares per participant `C(4, 2)` | 6 |

### Trade-off: growth

The number of shares grows quickly with `n` and `t`:

| `(t, n)` | Share sets | Shares per participant |
|----------|-----------:|------------------:|
| 2 of 3   | 3          | 2                 |
| 3 of 5   | 10         | 6                 |
| 3 of 6   | 20         | 10                |
| 4 of 7   | 35         | 20                |
| 5 of 9   | 126        | 70                |

For the intended use, a handful of participants, this is irrelevant. For large
groups, a different scheme would be more appropriate.

## Choosing the Participants

The selection of the people who receive a share is a deliberate and personal
decision. This project does not prescribe who should be chosen or how many
family members and friends should be included.

Things worth considering:

- **Trust:** every group of `t` participants can read everything.
- **Availability:** enough participants should realistically still be
  reachable many years from now.
- **Independence:** participants should not all live in the same household,
  so that shares are not lost together.
- **Understanding:** each participant should know why they hold a drive and
  what to do with it.

The choice of participants, and the values of `n` and `t`, reflect personal
circumstances and are intentionally not part of the software.

### Finding each other

The share files contain no information about the other participants, so a lost
or stolen drive reveals nothing about who else holds a share file. The participants do
not need to know each other in advance.

If you want the participants to be able to find each other in an emergency, you
can list them (with comments and contact hints) manually in the personal
README created from `templates/README.txt`. Whether to do this, and how much to
write down, is your decision: such a list is convenient in an emergency, but
anyone who finds a drive can read it.

## How It Works

### Creating the emergency folder

1. Collect all relevant documents and information.
2. Choose the secret. It can be any text (for example a password) or any
   file. Recommended: a long random password. The split page generates one
   for you; a password manager works as well.
3. Encrypt the emergency folder with an external encryption tool of your
   choice, using the secret as password (suggestion: 7-Zip, see
   "Encrypting the emergency folder" below). The tools of this project do not
   pack or encrypt.
4. Split the secret into share sets and shares and write one share file per
   participant. The only way is the split page
   [split.html](split.html): open it in a web browser, enter the secret and the
   numbers `n` and `t`, and download the share files. It tests its own result
   before offering the download.
5. Copy each share file onto a separate USB drive, together with the
   encrypted folder (for example `emergency-folder.7z`), the recovery page
   `recover.html` and a personalised copy of
   `templates/README.txt` and `templates/RECOVER.txt` (see "Templates" below), and
   hand it to the respective person.
6. Additionally store the encrypted folder (and a copy of this
   documentation and the recovery page) in other independent places, for
   example in cloud storage. This is where an updated version can be kept.
   The personal README names these places.
7. Keep the secret in a safe place, for example in a password manager.
   Without it you cannot create an updated version of the encrypted
   folder without distributing new share files to all participants.
   Securely discard all unencrypted copies of the information.

### Encrypting the emergency folder (a suggestion)

How the emergency folder is packed and encrypted is not part of this
program. Any tool that encrypts a folder with a password will do. A
suggestion is [7-Zip](https://www.7-zip.org/): it is free, open source,
available for many systems, and its 7z format with AES-256 encryption can
be opened by several programs. For example:

```
7z a -t7z -mhe=on emergency-folder.7z <folder>
```

`-mhe=on` also encrypts the file names. 7-Zip asks for the password, which
is the secret (so use a text secret, see [FORMAT.md](FORMAT.md), section 6).
Details and alternatives are up to you; this is a recommendation, not a
requirement. Keep a copy of the installer of the tool you used, so the
folder can be decrypted later.

### Recovering the emergency folder

Recovery has two parts: the recovery page reconstructs the secret from the
share files of at least `t` participants, and the encryption tool then
decrypts the encrypted folder with it.

The recovery page is the file [recover.html](recover.html). It opens in any
web browser, works offline and needs no installation, so participants do not
have to use a command line. It was chosen on purpose: a plain HTML file with
plain JavaScript, without libraries and without network access, is likely to
still open in decades, long after a compiled program for today's operating
systems has stopped working. As a fallback, technically skilled participants
can reconstruct the secret without the page, using the description in
[FORMAT.md](FORMAT.md) and the reference implementations [recover.py](recovery_ref/python/recover.py) (Python) and
[recover.rs](recovery_ref/rust/recover.rs) (Rust).

#### Instructions for participants

These steps are general. A version to place on the USB drives, with room for
personal details and advice, is [templates/RECOVER.txt](templates/RECOVER.txt).

1. **Collect the share files** of at least `t` participants (`t` is the line
   `threshold:` in every share file). It does not matter which ones.
2. **Put the secret together.** Open [recover.html](recover.html) in a web
   browser and load the share files. As soon as enough share files are
   loaded, the page shows the secret. Copy it with the "Copy" button.
3. **Open the encrypted folder** with the encryption tool (for example
   7-Zip), paste the secret when it asks for the password, and extract the
   content.

If something goes wrong:

| Message or problem                            | What to do |
|-----------------------------------------------|------------|
| "Not enough share files"                      | More drives are needed. Ask more participants. |
| "Share files do not belong together"          | Drives from different folders were mixed. Use only matching ones. |
| "Duplicate share file"                        | The same drive was loaded twice. Load each drive only once. |
| The encryption tool says "wrong password" or "data error" | Paste the secret again exactly. If it still fails, a share file may be damaged: repeat step 4 with other drives. Also try another copy or version of the encrypted folder. |
| A drive cannot be read                        | Ask another participant for their drive instead. |
| `recover.html` does not open or shows nothing | Open it with another browser (Firefox, Chrome, Edge, Safari) or on another computer. Technically skilled participants can use [FORMAT.md](FORMAT.md) and the reference implementations instead. |

## Documentation

| File                      | Purpose                                                    |
|---------------------------|------------------------------------------------------------|
| [README.md](README.md)    | Motivation and concept (this file)                         |
| [split.html](split.html)  | Offline split page for the person who creates the folder: creates the share files in a web browser |
| [recover.html](recover.html) | Offline recovery page: open it in a web browser to put the secret together |
| [recover.py](recovery_ref/python/recover.py) | Reference implementation of the recovery in Python (standard library only) |
| [recover.rs](recovery_ref/rust/recover.rs) | Second, independent reference implementation of the recovery in Rust (standard library only, build with `rustc`) |
| [FORMAT.md](FORMAT.md)    | Complete technical specification of all file formats       |
| [GLOSSARY.md](GLOSSARY.md) | Definition of the terms used in all documents             |
| [templates/README.txt](templates/README.txt)   | Example text for the USB drives: personal explanation, optional list of participants |
| [templates/RECOVER.txt](templates/RECOVER.txt) | Example recovery instructions to adapt and place on each USB drive |

### Templates

`templates/README.txt` and `templates/RECOVER.txt` are examples. Copy them, replace
everything marked with `[[ ... ]]` by your own text, and place the result on
the USB drive of each participant (as `README.txt` and
`RECOVER.txt`). Files for the USB drives are plain `.txt` files on purpose: a
double click opens them in any text editor, without installing anything. The
documentation in this repository uses `.md`. The drive of each person can be personalised, for instance
with a personal message. `templates/README.txt` also contains an optional section
in which you can list all participants manually and add comments.

## Usage

The tools are called `quorum-share`. Both steps run in a web browser, nothing
has to be installed:

- **Creating:** open [split.html](split.html) in a web browser.
- **Recovering:** open [recover.html](recover.html) in a web browser.

Both pages are single files without libraries and without network access.
They write and read exactly the format described in [FORMAT.md](FORMAT.md).

## Similar Projects and Background

Similar projects exist: tools that let several people open protected
information together, some of them also as an offline web page. They mostly
use Shamir's secret sharing and often encrypt the data themselves. This project
differs in a few points:

- It uses a combinatorial XOR scheme with one share set per group of `t`
  participants. It needs no mathematics beyond XOR, but it only suits small
  groups, because the number of share sets grows quickly (see the limit
  under "Limitations").
- The file formats are documented in detail, so that the secret can be
  reconstructed by hand, and there are two small independent reference
  implementations.
- The tools do not pack or encrypt. Any encryption tool can be used.

Originally I planned a complete program in Rust. After discussions with the
AI, I chose the current solution because of its simplicity and longevity:
plain HTML files with JavaScript are more likely to still run in decades than
a compiled program, and they can be used without a command line.

Much of this project, including the documentation and the tools, was
created with the help of AI. Please review the code and the documentation
yourself before you rely on them for something important.

## Limitations and Important Notes

- The number of share sets `C(n, t)` is limited to 3500, to keep the share
  files small. For example, `n = 14, t = 7` (3432) and `n = 15, t = 5` (3003)
  work, `n = 15, t = 7` (6435) does not.
- The scheme protects the key against fewer than `t` participants. It does
  **not** protect against `t` participants who decide to act together.
- Shares are not authenticated. A damaged or manipulated share leads to a
  wrong secret, which is detected when decryption of the folder fails. See
  [FORMAT.md](FORMAT.md) for the validation done before reconstruction.
- If more than `n - t` participants lose their share file, the secret is lost for
  good. Check the drives regularly and renew them if necessary.
- Secret sharing does not replace backups, careful handling of decrypted
  data or keeping the information up to date.

## Keeping It Alive

- Check the USB drives and backups periodically (every 1-2 years).
- Test the complete recovery procedure with the actual files.
- Keep the information in the folder up to date. When it changes, create a
  new encrypted folder and replace the copies on the USB drives and in the
  other locations. Note the date of the current version in the personal
  README.
- If the same secret is used again, the existing drives remain valid. If a
  new secret is generated, all drives must be replaced.
- Keep this documentation and the source code with the encrypted folder.
- Keep an independent minimal reference implementation of the recovery
  (see [recover.py](recovery_ref/python/recover.py) and
  [recover.rs](recovery_ref/rust/recover.rs)), and open `recover.html` in a
  current browser each time you check the drives.
- Keep a copy of the installer of the encryption tool (for example 7-Zip)
  together with the recovery page, and note its version.

## License

This project is released under the [MIT License](LICENSE).

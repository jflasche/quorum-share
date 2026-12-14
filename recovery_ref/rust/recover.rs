use iter_extension::{AllEqual, AllUnique};
use std::collections::HashMap;
use std::path::Path;
use std::process::ExitCode;
use tools::*;

static SUPPORTED_VERSION: &[&str] = &["1"];

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // Display, not Debug: no struct dump, no secret bytes in error output.
            eprintln!("Error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> AppResult<()> {
    let mut share_files = vec![];
    for argument in std::env::args().skip(1) {
        let share_file = ShareFile::from_file(Path::new(&argument))
            .map_err(|e| AppError::new(format!("{argument}: {e}")))?;
        share_files.push(share_file);
    }

    let Some(first) = share_files.first() else {
        return AppError::err("No share files given. Usage: recover SHAREFILE [SHAREFILE ...]");
    };
    let (threshold, secret_id) = (first.threshold, first.secret_id.clone());

    ensure(
        share_files
            .iter()
            .map(|s| (&s.secret_id, s.threshold))
            .all_equal(),
        "Share files do not belong together",
    )?;

    ensure(
        share_files.iter().map(|s| &s.share_file_id).all_unique(),
        "Duplicate share file",
    )?;

    ensure(
        share_files
            .iter()
            .flat_map(|f| &f.shares)
            .map(|s| s.bytes.len())
            .all_equal(),
        "Share files do not belong together",
    )?;

    ensure(
        share_files.len() >= usize::from(threshold),
        "Not enough share files",
    )?;

    // share_set_id -> (share_id -> bytes). A share_id counts only once per set.
    let mut share_sets: HashMap<String, HashMap<String, Vec<u8>>> = HashMap::new();
    for share in share_files.into_iter().flat_map(|f| f.shares) {
        let set = share_sets.entry(share.share_set_id).or_default();
        match set.get(&share.share_id) {
            Some(existing) => ensure(
                *existing == share.bytes,
                "Share files contradict each other (a file may be damaged)",
            )?,
            None => {
                set.insert(share.share_id, share.bytes);
            }
        }
    }

    share_sets.retain(|_, v| v.len() == usize::from(threshold));
    ensure(!share_sets.is_empty(), "Not enough share files")?;

    let secrets: Vec<Vec<u8>> = share_sets
        .into_values()
        .filter_map(|shares| {
            shares.into_values().reduce(|mut acc, v| {
                xor_array(&mut acc, &v);
                acc
            })
        })
        .collect();

    ensure(
        secrets.iter().all_equal(),
        "Share files contradict each other (a file may be damaged)",
    )?;

    let secret = secrets.into_iter().next().unwrap_or_default();
    // Do not use `?` on the UTF-8 error: it contains the secret bytes.
    let text = String::from_utf8(secret)
        .map_err(|_| AppError::new("The secret is not valid UTF-8 text"))?;

    println!("{text}");
    eprintln!("secret_id: {secret_id}");
    Ok(())
}

struct ShareFile {
    share_file_id: String,
    secret_id: String,
    threshold: u8,
    shares: Vec<Share>,
}

impl ShareFile {
    fn from_file(file: &Path) -> AppResult<Self> {
        let data = std::fs::read_to_string(file)?;
        let data = data.strip_prefix('\u{feff}').unwrap_or(&data); // ignore a BOM

        let mut lines = data
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l.trim()))
            .filter(|(_, l)| !l.is_empty());

        // The very first line must be the format version.
        let version = lines
            .next()
            .and_then(|(_, l)| l.split_once(':'))
            .filter(|(k, _)| k.trim() == "format_version")
            .map(|(_, v)| v.trim());
        let Some(version) = version else {
            return AppError::err("Unknown or missing format version (first line must be format_version)");
        };
        ensure(
            SUPPORTED_VERSION.contains(&version),
            format!("Unknown format version '{version}'"),
        )?;

        let mut header: HashMap<&str, &str> = HashMap::new();
        let mut shares = vec![];
        for (no, line) in lines {
            let fields: Vec<_> = line.split(':').map(str::trim).collect();
            match fields.as_slice() {
                [key, value] => {
                    ensure(
                        header.insert(key, value).is_none(),
                        format!("line {no}: header '{key}' occurs twice"),
                    )?;
                }
                [share_id, share_set_id, data] => shares.push(Share {
                    share_set_id: share_set_id.to_string(),
                    share_id: share_id.to_string(),
                    bytes: base64::decode(data)
                        .map_err(|e| AppError::new(format!("line {no}: {e}")))?,
                }),
                _ => return AppError::err(format!("line {no}: cannot be parsed")),
            }
        }

        let get = |key: &str| {
            header
                .get(key)
                .map(|v| v.to_string())
                .ok_or_else(|| AppError::new(format!("missing header '{key}'")))
        };
        let threshold: u8 = get("threshold")?
            .parse()
            .map_err(|_| AppError::new("invalid threshold"))?;
        ensure(threshold >= 1, "invalid threshold")?;
        ensure(!shares.is_empty(), "no shares")?;
        ensure(
            shares.iter().map(|s| &s.share_set_id).all_unique(),
            "a share_set_id occurs twice",
        )?;

        Ok(ShareFile {
            share_file_id: get("share_file_id")?,
            secret_id: get("secret_id")?,
            threshold,
            shares,
        })
    }
}

struct Share {
    share_set_id: String,
    share_id: String,
    bytes: Vec<u8>,
}

mod tools {
    use std::fmt;

    pub type AppResult<T> = Result<T, AppError>;

    #[derive(Debug)]
    pub struct AppError {
        pub message: String,
        pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
    }

    impl AppError {
        // Create a new error with just a text message
        pub fn new(msg: impl Into<String>) -> Self {
            Self {
                message: msg.into(),
                source: None,
            }
        }

        pub fn err<T>(msg: impl Into<String>) -> Result<T, AppError> {
            Err(Self::new(msg))
        }
    }

    /// `Ok(())` if `condition` holds, otherwise an error with the message.
    pub fn ensure(condition: bool, msg: impl Into<String>) -> AppResult<()> {
        if condition { Ok(()) } else { AppError::err(msg) }
    }

    // Required for the Error trait to format the error message
    impl fmt::Display for AppError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match &self.source {
                Some(err) => write!(f, "{}: {}", self.message, err),
                None => write!(f, "{}", self.message),
            }
        }
    }

    // Allows the `?` operator to automatically wrap ANY standard error
    impl<E> From<E> for AppError
    where
        E: std::error::Error + Send + Sync + 'static,
    {
        fn from(err: E) -> Self {
            Self {
                message: err.to_string(),
                source: Some(Box::new(err)),
            }
        }
    }

    pub fn xor_array(lhs: &mut [u8], rhs: &[u8]) {
        lhs.iter_mut().zip(rhs).for_each(|(l, r)| *l ^= r);
    }
}

mod iter_extension {
    use std::collections::HashSet;
    use std::hash::Hash;

    pub trait AllEqual {
        fn all_equal(&mut self) -> bool;
    }

    impl<T> AllEqual for T
    where
        T: Iterator,
        T::Item: PartialEq,
    {
        fn all_equal(&mut self) -> bool {
            match self.next() {
                None => true,
                Some(a) => self.all(|x| a == x),
            }
        }
    }

    pub trait AllUnique {
        fn all_unique(&mut self) -> bool;
    }

    impl<T> AllUnique for T
    where
        T: Iterator,
        T::Item: Eq + Hash,
    {
        fn all_unique(&mut self) -> bool {
            let mut used = HashSet::new();
            self.all(move |v| used.insert(v))
        }
    }
}

mod base64 {
    use crate::tools::{AppError, AppResult, ensure};

    /// Strict standard Base64 with padding (FORMAT.md, section 3.3).
    pub fn decode(s: &str) -> AppResult<Vec<u8>> {
        let b = s.as_bytes();
        ensure(
            !b.is_empty() && b.len() % 4 == 0,
            "Invalid base64: length is not a multiple of 4",
        )?;

        // '=' is only allowed at the very end, at most twice.
        let padding = b.iter().rev().take_while(|&&c| c == b'=').count();
        ensure(padding <= 2, "Invalid base64: too much padding")?;

        let mut values = Vec::with_capacity(b.len());
        for &c in &b[..b.len() - padding] {
            values.push(match c {
                b'A'..=b'Z' => c - 65,
                b'a'..=b'z' => c - 97 + 26,
                b'0'..=b'9' => c - 48 + 52,
                b'+' => 62,
                b'/' => 63,
                _ => return AppError::err(format!("Invalid char \"{}\" in base64", c as char)),
            });
        }

        // The unused bits of the last character must be zero.
        let unused_bits = match (padding, values.last()) {
            (1, Some(last)) => last & 0b11,
            (2, Some(last)) => last & 0b1111,
            _ => 0,
        };
        ensure(unused_bits == 0, "Invalid base64: non-zero padding bits")?;

        let mut bytes = Vec::with_capacity(b.len() / 4 * 3);
        for chunk in values.chunks(4) {
            let mut triple: u32 = 0;
            for (i, &v) in chunk.iter().enumerate() {
                triple |= (v as u32) << (18 - 6 * i as u32);
            }
            // 4 characters give 3 bytes, 3 give 2 bytes, 2 give 1 byte
            let count = chunk.len() * 6 / 8;
            bytes.extend_from_slice(&triple.to_be_bytes()[1..1 + count]);
        }
        Ok(bytes)
    }
}

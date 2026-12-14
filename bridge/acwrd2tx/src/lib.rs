//! Ancient Word 2 Text. The reader works on borrowed bytes, with no external services.
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
mod bytes;

use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Error {
    Malformed(&'static str),
    Unsupported(&'static str),
    Encrypted,
    Limit(&'static str),
    Cancelled,
    Unknown,
    InvalidArgument,
    Internal,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Malformed(reason) | Self::Unsupported(reason) | Self::Limit(reason) => reason,
            Self::Encrypted => "The document is encrypted. AcWrd2Tx cannot read protected text.",
            Self::Cancelled => "The caller canceled extraction.",
            Self::Unknown => "The input has no recognized Word document signature.",
            Self::InvalidArgument => "An argument is missing or outside the supported range.",
            Self::Internal => "AcWrd2Tx stopped after an internal error.",
        })
    }
}
impl std::error::Error for Error {}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Format {
    Word97,
    Word6,
    Windows,
    Os2,
    Xenix,
    Dos,
    Mac,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Document {
    pub format: Format,
    pub text: String,
    /// Nonfatal qualifications. An empty list does not imply visual fidelity.
    pub warnings: Vec<&'static str>,
}

/// Limits are per document. Applications may tighten the defaults.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub allocation_bytes: usize,
    pub work: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            input_bytes: 64 << 20,
            output_bytes: 32 << 20,
            allocation_bytes: 384 << 20,
            work: 512 << 20,
        }
    }
}

struct Budget<'a> {
    remaining: Limits,
    cancelled: &'a dyn Fn() -> bool,
    until_poll: usize,
}

impl Default for Budget<'_> {
    fn default() -> Self {
        Self {
            remaining: Limits::default(),
            cancelled: &|| false,
            until_poll: 0,
        }
    }
}

impl Budget<'_> {
    fn charge(&mut self, work: usize) -> Result<()> {
        self.remaining.work = self.remaining.work.checked_sub(work).ok_or(Error::Limit(
            "The document requires more work than the caller allows.",
        ))?;
        if work >= self.until_poll {
            if (self.cancelled)() {
                return Err(Error::Cancelled);
            }
            self.until_poll = 4096;
        } else {
            self.until_poll -= work;
        }
        Ok(())
    }

    fn allocate(&mut self, bytes: usize) -> Result<()> {
        self.remaining.allocation_bytes = self
            .remaining
            .allocation_bytes
            .checked_sub(bytes)
            .ok_or(Error::Limit("The document exceeds the memory budget."))?;
        Ok(())
    }

    fn output_limit(&self) -> usize {
        self.remaining.output_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn budgets_are_independent_and_do_not_wrap() {
        let mut budget = Budget::default();
        assert_eq!(budget.output_limit(), 32 << 20);
        assert!(budget.charge(usize::MAX).is_err());
        assert!(budget.allocate(usize::MAX).is_err());
        assert!(budget.charge(1).is_ok());
        budget.cancelled = &|| true;
        assert_eq!(budget.charge(4096), Err(Error::Cancelled));
    }
}

mod cfb;
mod early;
#[allow(unsafe_code)]
mod ffi;
mod text;
mod word6;
mod word97;

impl Error {
    /// The matching command-line exit code and C status.
    pub fn status(self) -> i32 {
        match self {
            Self::InvalidArgument => 2,
            Self::Unknown | Self::Unsupported(_) => 3,
            Self::Malformed(_) => 4,
            Self::Encrypted => 5,
            Self::Limit(_) => 6,
            Self::Cancelled => 7,
            Self::Internal => 8,
        }
    }
}

const INPUT_LIMIT: Error = Error::Limit("The document exceeds the input size limit.");
const COMPOUND_SIGNATURE: &[u8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";

/// Recover text from a single document without accessing the filesystem.
pub fn extract(data: &[u8]) -> Result<Document> {
    extract_with(data, Limits::default(), &|| false)
}

/// Poll the caller for cancellation on the current thread. The callback may
/// also block until the caller resumes the job. A true return discards output.
/// Limits above the built-in ceilings are reduced to those ceilings.
pub fn extract_with(data: &[u8], limits: Limits, cancelled: &dyn Fn() -> bool) -> Result<Document> {
    let ceiling = Limits::default();
    let remaining = Limits {
        input_bytes: limits.input_bytes.min(ceiling.input_bytes),
        output_bytes: limits.output_bytes.min(ceiling.output_bytes),
        allocation_bytes: limits.allocation_bytes.min(ceiling.allocation_bytes),
        work: limits.work.min(ceiling.work),
    };
    if data.len() > remaining.input_bytes {
        return Err(INPUT_LIMIT);
    }
    let mut budget = Budget {
        remaining,
        cancelled,
        until_poll: 0,
    };
    budget.charge(1)?;
    let document = if data.starts_with(COMPOUND_SIGNATURE) {
        let container = cfb::Compound::open(data, &mut budget)?;
        if container.contains("EncryptedPackage") || container.contains("EncryptionInfo") {
            return Err(Error::Encrypted);
        }
        if !container.contains("WordDocument") {
            return Err(Error::Unsupported(
                "The compound file has no Word document stream.",
            ));
        }
        let word = container.stream("WordDocument", &mut budget)?;
        if bytes::u16le(&word, 2)? >= 0xc0 {
            word97::parse(&word, &container, &mut budget)?
        } else {
            word6::parse(&word, &container, &mut budget)?
        }
    } else if data.starts_with(b"PK\x03\x04") || data.starts_with(b"PK\x05\x06") {
        return Err(Error::Unsupported(
            "ZIP archives, including DOCX documents, are outside the supported Word formats.",
        ));
    } else if data.starts_with(b"{\\rtf") {
        return Err(Error::Unsupported(
            "Rich Text Format documents are not supported.",
        ));
    } else if data.starts_with(b"%PDF-") {
        return Err(Error::Unsupported("PDF documents are not supported."));
    } else {
        early::parse(data, &mut budget)?
    };
    if document.text.len() > remaining.output_bytes {
        return Err(Error::Limit(
            "The extracted text exceeds the output size limit.",
        ));
    }
    if cancelled() {
        return Err(Error::Cancelled);
    }
    Ok(document)
}

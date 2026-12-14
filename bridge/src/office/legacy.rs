// SPDX-License-Identifier: GPL-3.0-only
//! Keep the Word 97 reader's visibility rules. Use the embedded AcWrd2Tx
//! library for older formats, without launching or installing another program.
use super::{paragraph_location, Output};
use acwrd2tx::{Error, Limits};
use anyhow::{anyhow, ensure, Result};
use std::fs::File;
use std::io::{Read, Seek};

mod word97;

const COMPOUND_SIGNATURE: &[u8; 8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";

pub(super) fn extract(mut file: File, out: &mut Output) -> Result<()> {
    let length = file.metadata()?.len();
    ensure!(
        length >= 2,
        "corrupt_document: The Word file ends before its header."
    );
    if length >= COMPOUND_SIGNATURE.len() as u64 {
        let mut signature = [0; 8];
        file.read_exact(&mut signature)?;
        // Once the native reader recognizes a Word 97–2003 document, preserve
        // all of its errors. Retrying could disclose deleted or hidden text.
        if &signature == COMPOUND_SIGNATURE && word97::read(&mut file, out)? {
            return Ok(());
        }
    }

    // Only the old formats need the whole file. Bound the allocation before
    // reading, use the same open handle, and let the caller check the revision.
    let limits = Limits::default();
    ensure!(
        length <= limits.input_bytes as u64,
        "resource_limit: AcWrd2Tx can read up to {} MiB per document.",
        limits.input_bytes / (1024 * 1024)
    );
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length as usize).map_err(|_| {
        anyhow!("resource_limit: There is not enough memory to read this Word document.")
    })?;
    file.rewind()?;
    bytes.resize(length as usize, 0);
    for chunk in bytes.chunks_mut(64 * 1024) {
        crate::search::checkpoint()?;
        file.read_exact(chunk)?;
    }
    let recovered =
        acwrd2tx::extract_with(&bytes, limits, &crate::search::stopped).map_err(document_error)?;
    drop(bytes);

    // AcWrd2Tx joins pieces, decodes characters, and converts paragraph breaks
    // before matching. Search, preview and Copy match all visit these same lines.
    out.warnings = recovered.warnings;
    let mut number = 0;
    for line in recovered.text.lines() {
        crate::search::checkpoint()?;
        if !line.trim().is_empty() {
            number += 1;
            let (location, label) = paragraph_location(number, None, None);
            out.push(line.to_owned(), location, label, None)?;
        }
    }
    Ok(())
}

fn document_error(err: Error) -> anyhow::Error {
    let code = match err {
        Error::Malformed(_) => "corrupt_document",
        Error::Unsupported(_) | Error::Unknown => "unsupported_document",
        Error::Encrypted => "encrypted_document",
        Error::Limit(_) => "resource_limit",
        Error::Cancelled => "canceled",
        Error::InvalidArgument | Error::Internal => "format",
    };
    anyhow!("{code}: {err}")
}

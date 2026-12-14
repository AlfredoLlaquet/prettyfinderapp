//! Flat Word documents for Windows and OS/2. See docs/windows.md.
use super::{read_stories, require_ascii, BAD_PIECES, BAD_RANGE, UNKNOWN_ENCODING};
use crate::bytes::{range, u16le, u32le};
use crate::text::Text;
use crate::{Budget, Document, Error, Format, Result};
use std::borrow::Cow;

const HEADER: usize = 384;
const WORD_ONE_EDITS: usize = 0x112;
const WORD_TWO_EDITS: usize = 0x11e;
const GLOSSARY: Error =
    Error::Unsupported("AcWrd2Tx cannot separate this Word glossary from the document.");

fn layout(data: &[u8]) -> Result<(Format, usize)> {
    Ok(match (u16le(data, 0)?, u16le(data, 2)?) {
        (0xa59b, 33) => (Format::Windows, WORD_ONE_EDITS),
        (0xa5db, 45) => (Format::Windows, WORD_TWO_EDITS),
        (0xa59c, 33)
            if matches!(u16le(data, 4)?, 0x2040 | 0x2042)
                && u16le(data, 6)? == 2
                && u16le(data, 12)? == 25 =>
        {
            (Format::Os2, WORD_ONE_EDITS)
        }
        (0xa59c, _) => {
            return Err(Error::Unsupported(
                "This Word for OS/2 header is unverified.",
            ))
        }
        _ => {
            return Err(Error::Unsupported(
                "This early Word for Windows version is unverified.",
            ))
        }
    })
}

pub(super) fn read(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    let (format, directory) = layout(data)?;
    let flags = u16le(data, 10)?;
    if flags & 0x100 != 0 {
        return Err(Error::Encrypted);
    }
    if flags & 2 != 0 {
        return Err(GLOSSARY);
    }
    let edited = flags & 4 != 0;
    let size = usize::from(u16le(data, directory + 4)?);
    if format == Format::Os2 && (size != 0 || flags & !8 != 1) {
        return Err(Error::Unsupported(
            "AcWrd2Tx has verified only ordinary Word for OS/2 templates.",
        ));
    }
    if edited != (size != 0) || (!edited && flags & 0xf0 != 0) {
        return Err(Error::Unsupported(
            "The save flags and edit table disagree. AcWrd2Tx cannot identify the current text.",
        ));
    }
    if u32le(data, 18)? != 0 || u32le(data, 24)? != HEADER as u32 {
        return Err(Error::Unsupported("This early Word header is unfamiliar."));
    }
    // Some original disks contain padding beyond the last byte Word wrote.
    // None of the document's offsets may refer to that padding.
    let data = data.get(..u32le(data, 32)? as usize).ok_or(BAD_RANGE)?;
    let end = u32le(data, 28)? as usize;
    let original = data.get(HEADER..end).ok_or(BAD_RANGE)?;
    let mut text = Text::new(format);
    if format == Format::Os2 {
        text.warn(
            "Word for OS/2 support is experimental. Hidden text and tracked deletions may appear.",
        );
    } else {
        text.warn("Early Word for Windows support is experimental. Hidden text and tracked deletions may appear.");
    }
    let next_page = usize::from(u16le(data, 8)?);
    if next_page != 0 {
        if edited || flags & 1 == 0 {
            return Err(GLOSSARY);
        }
        check_glossary(data, end, next_page * 512, directory, budget)?;
        text.warn("AcWrd2Tx omitted the separate glossary in this template.");
    }

    // Story lengths count the body, notes, headers, macros and annotations.
    // The last two contribute to the offsets but never to the printed text.
    let mut lengths = [0; 5];
    let mut total = 0usize;
    for (index, length) in lengths.iter_mut().enumerate() {
        *length = u32le(data, 52 + 4 * index)? as usize;
        total = total.checked_add(*length).ok_or(BAD_RANGE)?;
    }
    let (stories, pieces) = if edited {
        let start = u32le(data, directory)? as usize;
        if start < end {
            return Err(BAD_PIECES);
        }
        if lengths[1..].iter().any(|&count| count != 0) {
            total = total.checked_add(2).ok_or(BAD_RANGE)?;
        }
        let table = range(data, start, size)?;
        let (current, records) = assemble(&data[..start], table, total, budget)?;
        (Cow::Owned(current), records)
    } else {
        (Cow::Borrowed(original), &[][..])
    };

    let printable = lengths[0] + lengths[1] + lengths[2];
    let encoding = encoding(
        format,
        directory,
        u16le(data, 6)?,
        stories.get(..printable).ok_or(BAD_RANGE)?,
        &mut text,
        budget,
    )?;
    let stories =
        super::windows_tables::separate(data, stories, &mut lengths, pieces, &mut text, budget)?;
    read_stories(&stories, &lengths, b"\r\n", encoding, &[], text, budget)
}

fn encoding(
    format: Format,
    directory: usize,
    language: u16,
    printable: &[u8],
    text: &mut Text,
    budget: &mut Budget<'_>,
) -> Result<u16> {
    // English Word 1.x and OS/2 examples carry 2 here. Treating 2 as
    // a modern language identifier would silently select Bulgarian Cyrillic.
    if directory == WORD_ONE_EDITS && language == 2 {
        let mut space = false;
        for chunk in printable.chunks(4096) {
            budget.charge(chunk.len())?;
            for &byte in chunk {
                match byte {
                    0..=127 => (),
                    160 => space = true,
                    _ => return Err(UNKNOWN_ENCODING),
                }
            }
        }
        // Microsoft confirmed this value for Windows in Q81148. Its
        // interpretation on OS/2 rests only on the sample documents.
        if space && format == Format::Os2 {
            text.warn("AcWrd2Tx interprets byte 160 as a nonbreaking space in this OS/2 document.");
        }
        return Ok(1252);
    }
    Ok(match crate::word6::windows_code_page(language) {
        Some(page) => {
            text.warn("The document language suggests the encoding. Individual fonts may differ.");
            page
        }
        None => {
            require_ascii(printable, budget)?;
            text.warn(
                "The document language is uncertain. All printable stories use only ASCII bytes.",
            );
            1252
        }
    })
}

// A template can store a second document starting at a 512-byte
// page boundary. Accept only one ordinary glossary and never follow a chain.
fn check_glossary(
    data: &[u8],
    end: usize,
    start: usize,
    directory: usize,
    budget: &mut Budget<'_>,
) -> Result<()> {
    budget.charge(HEADER)?;
    let header = range(data, start, HEADER)?;
    let content = start + HEADER;
    let limit = u32le(header, 28)? as usize;
    if start < end
        || header[..8] != data[..8]
        || u16le(header, 8)? != 0
        || u16le(header, 10)? & !8 != 2
        || u32le(header, 24)? as usize != content
        || u32le(header, 32)? as usize != data.len()
        || header[56..68] != [0; 12]
        || u16le(header, directory + 4)? != 0
    {
        return Err(GLOSSARY);
    }
    let saved = data.get(content..limit).ok_or(GLOSSARY)?;
    let body = u32le(header, 52)? as usize;
    let annotations = u32le(header, 68)? as usize;
    if annotations == 0 {
        return if saved.len() == body {
            Ok(())
        } else {
            Err(GLOSSARY)
        };
    }

    // Only the Word 1.x and OS/2 contracts demonstrate this arrangement.
    // Count the annotation and the extra paragraph mark independently.
    let main = saved.get(..body).ok_or(GLOSSARY)?;
    let notes = saved.get(body..).ok_or(GLOSSARY)?;
    if directory != WORD_ONE_EDITS
        || !main.ends_with(b"\r\n")
        || !notes.ends_with(b"\r\n\r\n")
        || notes.len().checked_sub(2) != Some(annotations)
    {
        return Err(GLOSSARY);
    }

    // The final glossary entry stops before the body's closing mark.
    // The next position covers the entire annotation and final mark.
    let offset = u32le(header, 148)? as usize;
    let size = usize::from(u16le(header, 152)?);
    if offset < limit || size < 12 || size % 4 != 0 {
        return Err(GLOSSARY);
    }
    let entries = range(data, offset, size)?;
    if u32le(entries, 0)? != 0
        || u32le(entries, size - 8)? as usize != body - 2
        || u32le(entries, size - 4)? as usize != saved.len()
    {
        return Err(GLOSSARY);
    }
    let mut previous = 0;
    for at in (4..size).step_by(4) {
        budget.charge(4)?;
        let next = u32le(entries, at)?;
        if next <= previous {
            return Err(GLOSSARY);
        }
        previous = next;
    }
    Ok(())
}

// The last complete save is obsolete. There is deliberately no fallback
// to the original contiguous range if an edit record fails validation.
fn assemble<'a>(
    data: &[u8],
    mut table: &'a [u8],
    total: usize,
    budget: &mut Budget<'_>,
) -> Result<(Vec<u8>, &'a [u8])> {
    while table.first() == Some(&1) {
        let size = usize::from(u16le(table, 1)?) + 3;
        budget.charge(size)?;
        table = table.get(size..).ok_or(BAD_PIECES)?;
    }
    if table.first() != Some(&2) || usize::from(u16le(table, 1)?) + 3 != table.len() {
        return Err(BAD_PIECES);
    }
    let records = &table[3..];
    if records.len() < 16 || (records.len() - 4) % 12 != 0 || u32le(records, 0)? != 0 {
        return Err(BAD_PIECES);
    }
    // The 16-bit directory length bounds both arrays. Each new position
    // consumes four bytes and has one eight-byte physical descriptor.
    let count = (records.len() - 4) / 12;
    let descriptors = (count + 1) * 4;
    if total > data.len() - HEADER || u32le(records, 4 * count)? as usize != total {
        return Err(BAD_PIECES);
    }
    budget.allocate(total)?;
    let mut logical = Vec::new();
    logical
        .try_reserve_exact(total)
        .map_err(|_| Error::Limit("There is not enough memory to assemble the text."))?;
    for index in 0..count {
        budget.charge(12)?;
        let next = u32le(records, 4 * (index + 1))? as usize;
        let offset = u32le(records, descriptors + 8 * index + 2)? as usize;
        if next <= logical.len() || next > total || offset < HEADER {
            return Err(BAD_PIECES);
        }
        let piece = range(data, offset, next - logical.len())?;
        for chunk in piece.chunks(4096) {
            budget.charge(chunk.len())?;
            logical.extend_from_slice(chunk);
        }
    }
    Ok((logical, records))
}

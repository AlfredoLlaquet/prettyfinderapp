//! Word files from before the compound-file era. See docs/early.md for the
//! observed layouts, the limits on identification and the source of each rule.
use crate::bytes::{range, u16be, u32be};
use crate::text::Text;
use crate::{Budget, Document, Error, Format, Result};
use std::borrow::Cow;

mod dos;
#[cfg(test)]
mod dos_tests;
#[cfg(test)]
mod mac_font_tests;
mod mac_fonts;
#[cfg(test)]
mod tests;
mod windows;
mod windows_tables;
#[cfg(test)]
mod windows_tests;

const BAD_RANGE: Error = Error::Malformed("The text offsets and story lengths disagree.");
const BAD_PIECES: Error = Error::Malformed("The fast-save piece table is inconsistent.");
const UNKNOWN_ENCODING: Error = Error::Unsupported(
    "The document uses a character encoding that AcWrd2Tx cannot identify reliably.",
);

pub(crate) fn parse(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    budget.charge(data.len().min(384))?;
    match data {
        [0x9b | 0x9c | 0xdb, 0xa5, ..] => windows::read(data, budget),
        [0x31 | 0x32, 0xbe, ..] => dos::read(data, budget),
        [0xfe, 0x32 | 0x34 | 0x37, ..] => macintosh(data, budget),
        [0, 1..=63, ..] if data.get(65..73) == Some(b"WDBNMSWD") => {
            macintosh(mac_binary_data_fork(data)?, budget)
        }
        [0, 5, 0x16, 7, ..] => Err(Error::Unsupported(
            "This AppleDouble header contains no document. Open its companion data file.",
        )),
        _ => Err(Error::Unknown),
    }
}

fn require_ascii(bytes: &[u8], budget: &mut Budget<'_>) -> Result<()> {
    for chunk in bytes.chunks(4096) {
        budget.charge(chunk.len())?;
        if !chunk.is_ascii() {
            return Err(UNKNOWN_ENCODING);
        }
    }
    Ok(())
}

// The first 128 bytes are the wrapper, not part of any Word offset. Only
// use the declared data fork. The resource fork may contain unrelated data.
fn mac_binary_data_fork(data: &[u8]) -> Result<&[u8]> {
    let header = range(data, 0, 128)?;
    if header[74] != 0 || header[82] != 0 {
        return Err(Error::Malformed(
            "This MacBinary header has invalid reserved bytes.",
        ));
    }
    if matches!(header[122], 129 | 130) && u16be(header, 120)? != 0 {
        return Err(Error::Unsupported(
            "MacBinary secondary headers are unsupported.",
        ));
    }
    range(data, 128, u32be(header, 83)? as usize)
}

fn macintosh(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    let (begin, end, counts, directory, complex) = match (u16be(data, 0)?, u16be(data, 2)?) {
        (0xfe32, 0) if u16be(data, 4)? == 0xab00 => return macintosh_one(data, budget),
        (0xfe34, 0) => (0x78, 0x0e, 0x7c, 0x72, u16be(data, 10)? & 1 != 0),
        (0xfe37, 28 | 35) => (0x14, 0x18, 0x24, 0xac, u16be(data, 10)? & 0x2000 != 0),
        _ => {
            return Err(Error::Unsupported(
                "This Macintosh file does not use a verified Word document layout.",
            ))
        }
    };
    let start = u32be(data, begin)? as usize;
    let end = u32be(data, end)? as usize;
    if end < start || end > data.len() {
        return Err(BAD_RANGE);
    }
    if start != 256 {
        if start != 512 || complex || u16be(data, 2)? != 35 || u16be(data, 12)? != 25 {
            return Err(BAD_RANGE);
        }
        mac_fonts::check_extended_header(data, end, budget)?;
    }
    let mut lengths = [0; 3];
    for (index, length) in lengths.iter_mut().enumerate() {
        *length = u32be(data, counts + 4 * index)? as usize;
    }
    let size = usize::from(u16be(data, directory + 4)?);
    let mut fonts = mac_fonts::Fonts::read(data, budget)?;
    let stories = match (complex, size) {
        (false, 0) => {
            fonts.piece(start, 0..end - start, end - start, 0, budget)?;
            Cow::Borrowed(data.get(start..end).ok_or(BAD_RANGE)?)
        }
        (true, 0) | (false, _) => return Err(BAD_PIECES),
        (true, _) => {
            let at = u32be(data, directory)? as usize;
            if at < end {
                return Err(BAD_PIECES);
            }
            let table = range(data, at, size)?;
            Cow::Owned(mac_pieces(&data[..at], table, &mut fonts, budget)?)
        }
    };
    let mut text = Text::new(Format::Mac);
    text.warn(
        "Classic Macintosh Word support is experimental. AcWrd2Tx assumes Mac Roman for most text. Other fonts may change the meaning of characters. Hidden text may appear.",
    );
    if fonts.uncertain {
        text.warn(
            "AcWrd2Tx could not verify the Macintosh font records and used Mac Roman throughout.",
        );
    }
    read_stories(
        &stories,
        &lengths,
        b"\r",
        10000,
        &fonts.active,
        text,
        budget,
    )
}

// The earliest observed layout has no story directory. Verify the text
// range independently with the character formatting pages. Do not repair
// line endings or shift offsets in files damaged during transfer.
fn macintosh_one(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    let end = u32be(data, 14)? as usize;
    let paragraphs = usize::from(u16be(data, 18)?) * 128;
    let size = usize::from(u16be(data, 28)?) * 128;
    if end <= 128 || end > paragraphs || paragraphs >= size || size != data.len() {
        return Err(BAD_RANGE);
    }
    let formatting = data
        .get(end.div_ceil(128) * 128..paragraphs)
        .ok_or(BAD_RANGE)?;
    let mut position = 128;
    for page in formatting.chunks_exact(128) {
        budget.charge(128)?;
        let count = usize::from(page[127]);
        if !(1..=20).contains(&count) || u32be(page, 0)? as usize != position {
            return Err(BAD_RANGE);
        }
        for index in 0..count {
            let limit = u32be(page, 4 + 6 * index)? as usize;
            if limit <= position || limit > end {
                return Err(BAD_RANGE);
            }
            position = limit;
        }
    }
    let body = data.get(128..end).ok_or(BAD_RANGE)?;
    if position != end || !body.ends_with(b"\r") {
        return Err(BAD_RANGE);
    }
    let mut text = Text::new(Format::Mac);
    text.warn(
        "This resembles a Word 1 document for Macintosh. AcWrd2Tx assumes Mac Roman and reads notes in storage order.",
    );
    text.legacy(body, 10000, budget)?;
    text.finish(budget)
}

// Record any font changes, then use the character positions to determine how
// many bytes of each piece still belong to the document. Reading the old
// contiguous area in a fast save could disclose text the writer removed.
fn mac_pieces(
    data: &[u8],
    mut table: &[u8],
    fonts: &mut mac_fonts::Fonts,
    budget: &mut Budget<'_>,
) -> Result<Vec<u8>> {
    budget.charge(table.len())?;
    while table.first() == Some(&1) {
        let size = usize::from(u16be(table, 1)?);
        fonts.remember(table.get(3..3 + size).ok_or(BAD_PIECES)?, budget)?;
        table = table.get(3 + size..).ok_or(BAD_PIECES)?;
    }
    if table.first() != Some(&2) || usize::from(u16be(table, 1)?) + 3 != table.len() {
        return Err(BAD_PIECES);
    }
    let records = table.get(3..).ok_or(BAD_PIECES)?;
    if records.len() < 16 || (records.len() - 4) % 12 != 0 || u32be(records, 0)? != 0 {
        return Err(BAD_PIECES);
    }
    // A 16-bit table length bounds every index into the two arrays.
    let count = (records.len() - 4) / 12;
    let length = u32be(records, 4 * count)? as usize;
    if length > data.len() {
        return Err(BAD_PIECES);
    }
    budget.allocate(length)?;
    let mut logical = Vec::new();
    logical
        .try_reserve_exact(length)
        .map_err(|_| Error::Limit("There is not enough memory to assemble the text."))?;
    let descriptors = (count + 1) * 4;
    for index in 0..count {
        let next = u32be(records, (index + 1) * 4)? as usize;
        let offset = u32be(records, descriptors + index * 8 + 2)? as usize;
        if offset < 256 || next <= logical.len() || next > length {
            return Err(BAD_PIECES);
        }
        let piece = range(data, offset, next - logical.len())?;
        let change = u16be(records, descriptors + index * 8 + 6)?;
        fonts.piece(offset, logical.len()..next, length, change, budget)?;
        for chunk in piece.chunks(4096) {
            budget.charge(chunk.len())?;
            logical.extend_from_slice(chunk);
        }
    }
    Ok(logical)
}

fn read_stories(
    bytes: &[u8],
    lengths: &[usize],
    terminator: &[u8],
    encoding: u16,
    mut fonts: &[mac_fonts::Font],
    mut text: Text,
    budget: &mut Budget<'_>,
) -> Result<Document> {
    let mut remaining = bytes;
    for (index, &size) in lengths.iter().enumerate() {
        if size == 0 {
            continue;
        }
        let story = remaining.get(..size).ok_or(BAD_RANGE)?;
        remaining = &remaining[size..];
        if index >= 3 {
            continue;
        }
        if !story.ends_with(terminator) {
            return Err(BAD_RANGE);
        }
        if index != 0 {
            text.boundary(budget)?;
        }
        if fonts.is_empty() {
            text.legacy(story, encoding, budget)?;
        } else {
            let selected = fonts.get(..size).ok_or(BAD_RANGE)?;
            mac_fonts::decode(&mut text, story, selected, budget)?;
            fonts = &fonts[size..];
        }
    }
    // Secondary stories add one final paragraph mark outside their counts.
    // It carries no text, and printing it would add a spurious blank line.
    if !remaining.is_empty() && (remaining != terminator || lengths[1..].iter().all(|&n| n == 0)) {
        return Err(BAD_RANGE);
    }
    text.finish(budget)
}

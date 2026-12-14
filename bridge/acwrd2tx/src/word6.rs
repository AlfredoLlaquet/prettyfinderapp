//! Word 6 and Word 95 keep their indexes and text together in WordDocument.
//! See docs/word6-research.md for evidence, supported layouts, and remaining uncertainty.

use crate::bytes::{range, u16le, u32le};
use crate::cfb::Compound;
use crate::text::Text;
use crate::{Budget, Document, Error, Format, Result};

mod big5;
mod tables;
use tables::Edits;

const BAD_LENGTH: Error = Error::Malformed("Word's text lengths disagree with the saved document.");
const BAD_PIECES: Error = Error::Malformed("The Word 6 or Word 95 piece table is inconsistent.");
const BAD_FONTS: Error = Error::Malformed("The document has an incomplete font table.");
const PARAGRAPH_DESCRIPTOR_SIZE: usize = 7;
const UNKNOWN_ENCODING: Error = Error::Unsupported(
    "AcWrd2Tx could not establish the character encoding of this Word 6 or Word 95 document.",
);

pub(crate) fn parse(
    word: &[u8],
    _container: &Compound<'_>,
    budget: &mut Budget<'_>,
) -> Result<Document> {
    extract_stream(word, budget)
}

fn extract_stream(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    let identity = u16le(data, 0)?;
    if !matches!(identity, 0xa5dc | 0xa697 | 0xa699) {
        return Err(Error::Unsupported(
            "This document uses an unrecognized early Word format.",
        ));
    }
    let flags = u16le(data, 10)?;
    if flags & 0x0100 != 0 {
        return Err(Error::Encrypted);
    }
    if !matches!(u16le(data, 2)?, 101 | 104) {
        return Err(Error::Unsupported(
            "This version of the Word 6 file header is unsupported.",
        ));
    }
    if flags & 2 != 0 {
        return Err(Error::Unsupported(
            "This document contains only AutoText entries.",
        ));
    }

    let word = range(data, 0, u32le(data, 0x20)? as usize)?;
    let first = u32le(word, 0x18)? as usize;
    let end = u32le(word, 0x1c)? as usize;
    // The last 35 directory entries begin at byte 402. Some writers place a
    // font table after the directory, before text. Never assume a 768-byte header.
    if first < 402 + 35 * 8 || first > end || end > word.len() {
        return Err(BAD_LENGTH);
    }

    let encoding = Encoding::read(word, identity, flags, budget)?;
    let mut stories = Stories::read(word, encoding)?;
    let table_size = u32le(word, 0x164)? as usize;
    if flags & 4 != 0 {
        let table_start = u32le(word, 0x160)? as usize;
        let table = range(word, table_start, table_size)?;
        // fcMac describes the original text. Incremental edits can live beyond
        // it, but must precede the current piece table.
        let physical = range(word, 0, table_start)?;
        stories.read_pieces(physical, first, table, budget)?;
    } else {
        if table_size != 0 {
            return Err(BAD_PIECES);
        }
        let bytes = range(word, first, end - first)?;
        let width = stories.encoding.width();
        if bytes.len() % width != 0 {
            return Err(BAD_LENGTH);
        }
        let current = if width == 1
            && bytes.len() == stories.ends[7] + 2
            && has_two_terminators(word, bytes, budget)?
        {
            stories.text.warn(
                "Two extra paragraph marks follow the notes and headers. AcWrd2Tx kept only the declared text.",
            );
            &bytes[..stories.ends[7]]
        } else {
            bytes
        };
        stories.check_length(current.len() / width)?;
        stories.read_piece(first, current, Edits::default(), budget)?;
    }
    stories.text.finish(budget)
}

// Two revision 101 saves use a second terminal paragraph mark. Check both
// position tables and the physical text before accepting this exception.
fn has_two_terminators(word: &[u8], bytes: &[u8], budget: &mut Budget<'_>) -> Result<bool> {
    let notes = u32le(word, 56)?;
    let headers = u32le(word, 60)?;
    if u16le(word, 2)? != 101
        || notes < 2
        || headers < 1
        || word[64..84].iter().any(|&byte| byte != 0)
        || !bytes.ends_with(b"\r\r")
    {
        return Ok(false);
    }
    // Both counts belong to a checked total no larger than i32::MAX.
    for (index, limit, last) in [(3, notes - 2, notes + 4), (11, headers - 1, headers + 2)] {
        let positions = directory_entry(word, index)?;
        if positions.len() < 12
            || positions.len() % 4 != 0
            || u32le(positions, 0)? != 0
            || u32le(positions, positions.len() - 8)? != limit
            || u32le(positions, positions.len() - 4)? != last
        {
            return Ok(false);
        }
        for offset in (4..positions.len()).step_by(4) {
            budget.charge(4)?;
            if u32le(positions, offset - 4)? > u32le(positions, offset)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

struct Stories<'a> {
    encoding: Encoding<'a>,
    ends: [usize; 8],
    position: usize,
    story: usize,
    text: Text,
}

impl<'a> Stories<'a> {
    fn read(word: &[u8], encoding: Encoding<'a>) -> Result<Self> {
        let mut ends = [0; 8];
        let mut total = 0usize;
        for (index, end) in ends.iter_mut().enumerate() {
            let count = u32le(word, 0x34 + index * 4)? as usize;
            total = total.checked_add(count).ok_or(BAD_LENGTH)?;
            *end = total;
        }
        if total > i32::MAX as usize {
            return Err(BAD_LENGTH);
        }
        Ok(Self {
            encoding,
            ends,
            position: 0,
            story: 0,
            text: Text::new(Format::Word6),
        })
    }

    fn check_length(&self, length: usize) -> Result<()> {
        let total = self.ends[7];
        // An extra paragraph mark can terminate a document with secondary text.
        if length == total || (self.ends[0] != total && length == total + 1) {
            Ok(())
        } else {
            Err(BAD_LENGTH)
        }
    }

    fn read_pieces(
        &mut self,
        physical: &[u8],
        first: usize,
        mut data: &[u8],
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        // Skip property records by their declared sizes. Never look for the
        // marker byte inside a record, where the same value can occur as data.
        let groups = data;
        let mut properties = 0;
        while data.first() == Some(&1) {
            let size = usize::from(u16le(data, 1)?) + 3;
            budget.charge(size)?;
            data = data.get(size..).ok_or(BAD_PIECES)?;
            properties += 1;
        }
        if data.first() != Some(&2) {
            return Err(BAD_PIECES);
        }
        let length = u32le(data, 1)? as usize;
        if length < 16 || (length - 4) % 12 != 0 || data.len() - 5 != length {
            return Err(BAD_PIECES);
        }
        let count = (length - 4) / 12;
        let (positions, descriptors) = data[5..].split_at(4 * (count + 1));
        if u32le(positions, 0)? != 0 {
            return Err(BAD_PIECES);
        }
        self.check_length(u32le(positions, 4 * count)? as usize)?;
        for (index, descriptor) in descriptors.chunks_exact(8).enumerate() {
            budget.charge(12)?;
            let end = u32le(positions, 4 * (index + 1))? as usize;
            let offset = u32le(descriptor, 2)? as usize;
            let modifier = u16le(descriptor, 6)?;
            if offset < first
                || end <= self.position
                || (modifier & 1 != 0 && usize::from(modifier >> 1) >= properties)
            {
                return Err(BAD_PIECES);
            }
            let size = (end - self.position)
                .checked_mul(self.encoding.width())
                .ok_or(BAD_PIECES)?;
            let edits = Edits { groups, modifier };
            self.read_piece(offset, range(physical, offset, size)?, edits, budget)?;
        }
        Ok(())
    }

    fn read_piece(
        &mut self,
        mut offset: usize,
        mut data: &[u8],
        edits: Edits<'_>,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        let width = self.encoding.width();
        while !data.is_empty() {
            while self.story < self.ends.len() && self.ends[self.story] == self.position {
                self.story += 1;
            }
            if self.story == self.ends.len() {
                if data.len() != width || !matches!(data, [13] | [13, 0]) {
                    return Err(BAD_LENGTH);
                }
                self.position += 1;
                return Ok(());
            }
            let count = (self.ends[self.story] - self.position).min(data.len() / width);
            let (part, rest) = data.split_at(count * width);
            // Count macro and annotation positions without interpreting their bytes.
            if !matches!(self.story, 3 | 4) {
                if self.story != 0 && self.position == self.ends[self.story - 1] {
                    self.text.boundary(budget)?;
                }
                self.encoding
                    .append(&mut self.text, part, offset, edits, budget)?;
            }
            data = rest;
            self.position += count;
            offset += part.len();
        }
        Ok(())
    }
}

// Primary language identifiers distinguish scripts for this subset. The
// Croatian and Serbian identifiers share the same primary code, so keep the
// sublanguage there. Unknown languages never inherit the host's locale.
pub(crate) fn windows_code_page(language: u16) -> Option<u16> {
    Some(match language & 0x3ff {
        0x05 | 0x0e | 0x15 | 0x18 | 0x1b | 0x1c | 0x24 => 1250,
        0x1a if matches!(language, 0x041a | 0x081a) => 1250,
        0x1a if language == 0x0c1a => 1251,
        0x02 | 0x19 | 0x22 | 0x23 | 0x2f => 1251,
        0x03
        | 0x06
        | 0x07
        | 0x09..=0x0c
        | 0x0f
        | 0x10
        | 0x13
        | 0x14
        | 0x16
        | 0x1d
        | 0x21
        | 0x2d
        | 0x36
        | 0x3e
        | 0x56 => 1252,
        0x08 => 1253,
        0x1f => 1254,
        0x0d => 1255,
        0x01 | 0x20 | 0x29 => 1256,
        0x25..=0x27 => 1257,
        0x2a => 1258,
        0x1e => 874,
        _ => return None,
    })
}

fn directory_entry(word: &[u8], index: usize) -> Result<&[u8]> {
    let pair = 0x58 + index * 8;
    let size = u32le(word, pair + 4)? as usize;
    if size == 0 {
        return Ok(&[]);
    }
    range(word, u32le(word, pair)? as usize, size)
}

fn font_charsets(word: &[u8], budget: &mut Budget<'_>) -> Result<Vec<u8>> {
    let table = directory_entry(word, 15)?;
    if table.is_empty() {
        return Ok(Vec::new());
    }
    if usize::from(u16le(table, 0)?) != table.len() {
        return Err(BAD_FONTS);
    }
    let mut records = &table[2..];
    let capacity = records.len() / 7;
    budget.allocate(capacity)?;
    let mut charsets = Vec::new();
    charsets
        .try_reserve_exact(capacity)
        .map_err(|_| Error::Limit("The font list is too large."))?;
    while let Some(&size) = records.first() {
        let size = usize::from(size) + 1;
        if size < 7 || size > records.len() {
            return Err(BAD_FONTS);
        }
        budget.charge(size)?;
        charsets.push(records[4]);
        records = &records[size..];
    }
    Ok(charsets)
}

struct Encoding<'a> {
    word: &'a [u8],
    fonts: Vec<u8>,
    pages: &'a [u8],
    paragraphs: Option<&'a [u8]>,
    regional_fonts: bool,
    default_page: Option<u16>,
    two_byte: Option<TwoByte>,
}

#[derive(Clone, Copy)]
enum TwoByte {
    Japanese,
    TraditionalChinese,
}

fn cp950(unit: u16) -> Option<char> {
    if unit <= 127 {
        return char::from_u32(u32::from(unit));
    }
    let [lead, trail] = unit.to_be_bytes();
    let index = match trail {
        0x40..=0x7e => trail - 0x40,
        0xa1..=0xfe => 63 + (trail - 0xa1),
        _ => return None,
    };
    let value = *big5::row(lead)?.get(usize::from(index))?;
    if value == 0 {
        return None;
    }
    char::from_u32(u32::from(value))
}

impl<'a> Encoding<'a> {
    fn read(word: &'a [u8], identity: u16, flags: u16, budget: &mut Budget<'_>) -> Result<Self> {
        let fonts = font_charsets(word, budget)?;
        let language = windows_code_page(u16le(word, 6)?);
        let revision = u16le(word, 2)?;
        let two_byte = match identity {
            0xa697 => Some(TwoByte::Japanese),
            0xa699 if revision == 101 && flags & 4 == 0 && word[18] == 0 => {
                Some(TwoByte::TraditionalChinese)
            }
            0xa699 => return Err(Error::Unsupported(
                "AcWrd2Tx supports only the full Windows revision 101 save for this Traditional Chinese layout.",
            )),
            _ => None,
        };
        if two_byte.is_some() != (flags & 0x1000 != 0) {
            return Err(UNKNOWN_ENCODING);
        }
        let default_page = match (word[18], u16le(word, 20)?) {
            (0, 0) => language,
            (1, 256) if language == Some(1252) || two_byte.is_some() => Some(10000),
            // These Macintosh saves specify Windows text and Macintosh tables.
            (1, 0)
                if revision == 104
                    && language == Some(1252)
                    && u16le(word, 22)? == 256
                    && fonts.contains(&77)
                    && two_byte.is_none() =>
            {
                language
            }
            _ => return Err(UNKNOWN_ENCODING),
        };
        if let Some(encoding) = two_byte {
            let required = match encoding {
                TwoByte::Japanese => 128,
                TwoByte::TraditionalChinese => 136,
            };
            if !fonts.contains(&required)
                || fonts
                    .iter()
                    .any(|&c| c != required && matches!(c, 128 | 129 | 134 | 136))
            {
                return Err(UNKNOWN_ENCODING);
            }
        }
        // Revision 104 can override the character set even when no font
        // identifies a different alphabet. This occurs in pasted text.
        let regional_fonts = fonts.iter().any(|c| !matches!(c, 0 | 1 | 2 | 77));
        let pages = if two_byte.is_none() && (revision == 104 || regional_fonts) {
            page_index(word, 12, budget)?
        } else {
            &[]
        };
        let paragraphs = if two_byte.is_none() {
            match page_index(word, 13, budget) {
                Ok(index) => Some(index),
                Err(Error::Malformed(_)) => None,
                Err(other) => return Err(other),
            }
        } else {
            None
        };
        Ok(Self {
            word,
            fonts,
            pages,
            paragraphs,
            regional_fonts,
            default_page,
            two_byte,
        })
    }

    fn width(&self) -> usize {
        if self.two_byte.is_some() {
            2
        } else {
            1
        }
    }

    fn append(
        &self,
        text: &mut Text,
        bytes: &[u8],
        offset: usize,
        edits: Edits<'_>,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        if let Some(encoding) = self.two_byte {
            let (decode, warning, missing): (fn(u16) -> Option<char>, _, _) = match encoding {
                TwoByte::Japanese => (
                    crate::text::cp932,
                    "AcWrd2Tx inferred Japanese from the document's font table. Some symbols may differ.",
                    "AcWrd2Tx replaced an unrecognized Japanese character with U+FFFD.",
                ),
                TwoByte::TraditionalChinese => (
                    cp950,
                    "AcWrd2Tx inferred Traditional Chinese from the document's header and fonts. Some symbols may differ.",
                    "AcWrd2Tx replaced an unrecognized Traditional Chinese character with U+FFFD.",
                ),
            };
            text.warn(warning);
            for block in bytes.chunks(2048) {
                budget.charge(block.len())?;
                let mut units = [0u16; 1024];
                for (unit, pair) in units.iter_mut().zip(block.chunks_exact(2)) {
                    let code = u16::from_le_bytes([pair[0], pair[1]]);
                    *unit = match decode(code) {
                        Some(c) => c as u16,
                        None => {
                            text.warn(missing);
                            0xfffd
                        }
                    };
                }
                text.utf16(units[..block.len() / 2].iter().copied(), budget)?;
            }
            return Ok(());
        }
        self.append_table_rows(text, bytes, offset, edits, budget)
    }

    fn single_byte(
        &self,
        text: &mut Text,
        mut data: &[u8],
        mut offset: usize,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        budget.charge(data.len())?;
        if data.is_ascii() {
            return text.utf16(data.iter().copied().map(u16::from), budget);
        }
        text.warn("AcWrd2Tx used the document's language and font information. Some characters may differ.");
        while !data.is_empty() {
            let (span, page) = self.character_run(offset, data.len(), budget)?;
            let (run, rest) = data.split_at(span);
            if run.is_ascii() {
                text.utf16(run.iter().copied().map(u16::from), budget)?;
            } else {
                text.legacy(run, page.ok_or(UNKNOWN_ENCODING)?, budget)?;
            }
            offset += run.len();
            data = rest;
        }
        Ok(())
    }

    fn character_run(
        &self,
        offset: usize,
        remaining: usize,
        budget: &mut Budget<'_>,
    ) -> Result<(usize, Option<u16>)> {
        if self.pages.is_empty() {
            return Ok((remaining, self.default_page));
        }
        let (_, end, record) = formatting(self.word, self.pages, offset, 1, budget)?;
        let span = remaining.min(end - offset);
        let Some((&length, bytes)) = record.split_first() else {
            return Ok((span, self.default_page));
        };
        let properties = range(bytes, 0, usize::from(length))?;
        budget.charge(properties.len())?;
        let direct = direct_properties(properties)?;
        if let Some(charset) = direct.charset {
            let page = match (charset, self.default_page) {
                (0, Some(1252 | 10000)) => Some(1252),
                (256, Some(1252 | 10000)) => Some(10000),
                _ => None,
            };
            return Ok((span, page));
        }
        let page = match direct.font.and_then(|index| self.fonts.get(index)) {
            Some(161) => Some(1253),
            Some(162) => Some(1254),
            Some(163) => Some(1258),
            Some(177) => Some(1255),
            Some(178) => Some(1256),
            Some(186) => Some(1257),
            Some(204) => Some(1251),
            Some(222) => Some(874),
            Some(238) => Some(1250),
            Some(0 | 1 | 77) | None => self.default_page,
            Some(2) if !self.regional_fonts => self.default_page,
            Some(_) => None,
        };
        Ok((span, page))
    }
}

// Both formatting indexes contain four-byte boundaries and two-byte page
// numbers. The final boundary has no page number.
fn page_index<'a>(word: &'a [u8], slot: usize, budget: &mut Budget<'_>) -> Result<&'a [u8]> {
    let pages = directory_entry(word, slot)?;
    if !pages.is_empty() {
        if pages.len() < 10 || (pages.len() - 4) % 6 != 0 {
            return Err(BAD_FONTS);
        }
        for i in 0..(pages.len() - 4) / 6 {
            budget.charge(6)?;
            if u32le(pages, i * 4)? >= u32le(pages, i * 4 + 4)? {
                return Err(BAD_FONTS);
            }
        }
    }
    Ok(pages)
}

fn formatting<'a>(
    word: &'a [u8],
    pages: &[u8],
    offset: usize,
    descriptor_size: usize,
    budget: &mut Budget<'_>,
) -> Result<(usize, usize, &'a [u8])> {
    let count = (pages.len() - 4) / 6;
    let (index, next) = containing_interval(pages, count, offset, budget)?;
    let number = u16le(pages, (count + 1) * 4 + 2 * index)?;
    let page = range(word, usize::from(number) * 512, 512)?;
    let runs = usize::from(page[511]);
    let descriptors = (runs + 1) * 4;
    let records = descriptors + runs * descriptor_size;
    if runs == 0 || records > 511 {
        return Err(BAD_FONTS);
    }
    let (run, end) = containing_interval(page, runs, offset, budget)?;
    let start = u32le(page, run * 4)? as usize;
    if descriptor_size == PARAGRAPH_DESCRIPTOR_SIZE
        && (start < u32le(pages, index * 4)? as usize || end > next)
    {
        return Err(Error::Malformed(
            "The paragraph extends beyond its formatting page.",
        ));
    }
    let location = usize::from(page[descriptors + descriptor_size * run]) * 2;
    let record = if location == 0 {
        &[]
    } else {
        if location < records {
            return Err(BAD_FONTS);
        }
        &page[location..511]
    };
    Ok((start, next.min(end), record))
}

// Return the index and exclusive end of the run containing this byte. Only
// a verified forward interval can advance the decoder.
fn containing_interval(
    table: &[u8],
    count: usize,
    offset: usize,
    budget: &mut Budget<'_>,
) -> Result<(usize, usize)> {
    let (mut low, mut high) = (0, count);
    while low + 1 < high {
        budget.charge(4)?;
        let mid = low + (high - low) / 2;
        if u32le(table, mid * 4)? as usize <= offset {
            low = mid;
        } else {
            high = mid;
        }
    }
    let start = u32le(table, low * 4)? as usize;
    let end = u32le(table, high * 4)? as usize;
    if start > offset || end <= offset {
        return Err(BAD_FONTS);
    }
    Ok((low, end))
}

#[derive(Default)]
struct DirectProperties {
    font: Option<usize>,
    charset: Option<u16>,
}

// A byte inside an unknown operand must never become a font number or a
// character set. Read a property only at a known record boundary.
fn direct_properties(mut properties: &[u8]) -> Result<DirectProperties> {
    let mut direct = DirectProperties::default();
    while let Some((&opcode, rest)) = properties.split_first() {
        let size = match opcode {
            73 => {
                direct.charset = match rest.first() {
                    Some(0) => None,
                    Some(1) => Some(u16le(rest, 1)?),
                    _ => return Err(BAD_FONTS),
                };
                3
            }
            85..=92 | 94 | 98 | 104 | 117 => 1,
            96 | 97 | 99 => 2,
            93 => {
                direct.font = Some(usize::from(u16le(rest, 0)?));
                2
            }
            _ => return Ok(DirectProperties::default()),
        };
        properties = rest.get(size..).ok_or(BAD_FONTS)?;
    }
    Ok(direct)
}

#[cfg(test)]
mod tests;

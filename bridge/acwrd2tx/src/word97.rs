//! Microsoft Word binary documents from Word 97 onward.
//!
//! Independent implementation of [MS-DOC], revision 12.5 (February 17, 2026).
//! See <https://learn.microsoft.com/en-us/openspecs/office_file_formats/ms-doc/>.
//! Sections 2.3 and 2.4.1 define the document parts and text retrieval, §2.5
//! defines the file information block (FIB), and §2.8.35 defines PlcPcd.
//! The structure names below refer to that specification.
//!
//! Only the active piece table supplies text, even after an incremental save.
//! We never scan physical gaps for strings. We omit the separate comment part,
//! unused text boxes, header separator stories and AutoText. We do not render
//! style or revision properties. Hidden text and tracked deletions that Word
//! retains in an active text range can still appear in the output.

use crate::bytes::{range, u16le, u32le};
use crate::cfb::Compound;
use crate::text::Text;
use crate::{Budget, Document, Error, Format, Result};

mod fields;
mod revisions;
mod tables;

#[cfg(test)]
mod tests;

pub(crate) fn parse(
    word: &[u8],
    container: &Compound<'_>,
    budget: &mut Budget<'_>,
) -> Result<Document> {
    let header = Header::read(word)?;
    let table = container.stream(header.table_name, budget)?;
    header.extract(&table, Some(container), budget)
}

// The first 93 offset and length pairs (FibRgFcLcb97) are common to all
// supported versions. Each index counts pairs, not bytes.
const PAIRS_START: usize = 154;
const FOOTNOTES: usize = 3;
const HEADERS: usize = 11;
const CHARACTER_PAGES: usize = 12;
const PARAGRAPH_PAGES: usize = 13;
const MAIN_FIELDS: usize = 16;
const COMPLEX_FILE_INFORMATION: usize = 33;
const ENDNOTES: usize = 47;
const TEXT_BOXES: usize = 56;
const HEADER_TEXT_BOXES: usize = 58;
const BAD_LENGTH: Error = Error::Malformed("Word's text lengths disagree with the piece table.");
const BAD_PIECES: Error = Error::Malformed("The Word text pieces are incomplete or out of order.");

struct Header<'a> {
    word: &'a [u8],
    table_name: &'static str,
    header_end: usize,
    unusual_header: bool,
    lengths: [usize; 7],
    total: usize,
}

impl<'a> Header<'a> {
    fn read(data: &'a [u8]) -> Result<Self> {
        if u16le(data, 0)? != 0xa5ec {
            return Err(Error::Unknown);
        }
        let flags = u16le(data, 10)?;
        // Check before reading protected bytes. Obfuscation also sets fEncrypted.
        if flags & 0x0100 != 0 {
            return Err(Error::Encrypted);
        }
        if flags & 0x0002 != 0 {
            return Err(Error::Unsupported(
                "This document contains only AutoText entries.",
            ));
        }
        let table_name = if flags & 0x0200 == 0 {
            "0Table"
        } else {
            "1Table"
        };

        // FibRgLw97.cbMac excludes unused bytes at the end of WordDocument.
        if u16le(data, 32)? != 14 || u16le(data, 62)? != 22 {
            return Err(Error::Malformed(
                "Word's file information block has invalid section sizes.",
            ));
        }
        let word = range(data, 0, u32le(data, 64)? as usize)?;
        let pairs = usize::from(u16le(word, 152)?);
        let extension = PAIRS_START + 8 * pairs;
        let extra_words = usize::from(u16le(word, extension)?);
        let header_end = extension + 2 + 2 * extra_words;
        range(word, 0, header_end)?;

        // FibRgCswNew.nFibNew takes precedence. Some exporters put the
        // effective version directly in FibBase and omit the extension.
        let version = u16le(word, if extra_words == 0 { 2 } else { extension + 2 })?;
        // The 176 research examples in docs/extensions.md use one of two
        // four-word extensions. Accept only the observed combinations. The
        // common prefix, story lengths and active text still have to agree.
        let four_word_extension = extra_words == 4
            && u16le(word, 2)? == 0x00c1
            && u16le(word, 12)? == 0x00bf
            && word[18..24] == [1, 17, 0, 1, 0, 1]
            && u16le(word, extension + 4)? == 15
            && matches!(
                (version, pairs, u16le(word, extension + 6)?),
                (0x00c3, 108, 0x00e5) | (0x0101, 136, 0x0104)
            )
            && u16le(word, extension + 8)? <= 2;
        let expected = match version {
            0x00c3 if four_word_extension => (108, 4),
            0x00c0..=0x00c2 => (93, 0), // Word 97 variants, §2.5.2 product note 11.
            0x00d9 => (108, 2),
            0x0101 => (136, 2),
            0x010c => (164, 2),
            0x0112 => (183, 5),
            _ => {
                return Err(Error::Unsupported(
                    "This Word binary format version is not supported.",
                ))
            }
        };
        // Two Open Preservation Foundation specimens (SHA-256 prefixes
        // 877d1dcf08b9 and 7aee318e450b) use different extension sizes.
        // Both have an intact common prefix and matching logical lengths.
        let unusual_header = four_word_extension
            || matches!(
                (version, pairs, extra_words),
                (0x010c, 163, 2) | (0x010c, 183, 7)
            );
        if !unusual_header
            && (pairs != expected.0 || (extra_words != 0 && extra_words != expected.1))
        {
            return Err(Error::Malformed(
                "The size of the Word header does not match its version.",
            ));
        }

        // Offset 88 is reserved in FibRgLw97. It does not describe a text part.
        let mut lengths = [0; 7];
        let mut total = 0usize;
        for (length, offset) in lengths.iter_mut().zip([76, 80, 84, 92, 96, 100, 104]) {
            *length = u32le(word, offset)? as usize;
            total = total
                .checked_add(*length)
                .filter(|&n| n <= i32::MAX as usize)
                .ok_or(BAD_LENGTH)?;
        }
        Ok(Self {
            word,
            table_name,
            header_end,
            unusual_header,
            lengths,
            total,
        })
    }

    fn record<'t>(&self, table: &'t [u8], index: usize) -> Result<&'t [u8]> {
        let pair = PAIRS_START + 8 * index;
        let size = u32le(self.word, pair + 4)? as usize;
        if size == 0 {
            return Ok(&[]);
        }
        range(table, u32le(self.word, pair)? as usize, size)
    }

    fn extract(
        &self,
        table: &[u8],
        container: Option<&Compound<'_>>,
        budget: &mut Budget<'_>,
    ) -> Result<Document> {
        let mut text = Text::new(Format::Word97);
        if self.unusual_header {
            text.warn("The Word header has a nonstandard extension. AcWrd2Tx used the common text records.");
        }
        if let Ok(index) = self.record(table, CHARACTER_PAGES) {
            if revisions::marked(self.word, index, budget)? {
                text.warn("Word recorded tracked deletions. The recovered text may include deleted passages. Review it before sharing.");
            }
        }
        let clx = self.record(table, COMPLEX_FILE_INFORMATION)?;
        // Section 2.3 requires one additional, undisplayed paragraph mark
        // whenever there is a secondary part. No story includes that mark.
        let guard = usize::from(self.total > self.lengths[0]);
        let paragraphs = tables::Paragraphs::read(
            self.record(table, PARAGRAPH_PAGES),
            container,
            budget,
            &mut text,
        )?;
        let mut pieces = Pieces::read(self, clx, self.total + guard, paragraphs, budget)?;
        pieces.main_story(
            self.lengths[0],
            self.record(table, MAIN_FIELDS),
            &mut text,
            budget,
        )?;
        let mut start = self.lengths[0];
        let parts = [
            FOOTNOTES,
            HEADERS,
            0,
            ENDNOTES,
            TEXT_BOXES,
            HEADER_TEXT_BOXES,
        ];
        for (&length, index) in self.lengths[1..].iter().zip(parts) {
            // Advance over the comment document without passing it to Text.
            if length != 0 && index != 0 {
                let locations = self.record(table, index)?;
                if locations.is_empty() {
                    text.warn("A Word story index is missing. Extra paragraph marks or unused text may remain.");
                    pieces.emit(start, start + length, &mut text, budget)?;
                } else {
                    let stories = Stories::read(locations, index, length, budget)?;
                    for ordinal in 0..stories.count {
                        budget.charge(4)?;
                        if let Some((from, to)) = stories.bounds(ordinal)? {
                            pieces.emit(start + from, start + to, &mut text, budget)?;
                        }
                    }
                }
            }
            start += length;
        }
        text.finish(budget)
    }
}

/// Each note, header, footer or text box has positions relative to its part.
/// Read the index in place. A single piece can span many stories and a single
/// story can span many pieces.
struct Stories<'a> {
    positions: &'a [u8],
    boxes: &'a [u8],
    headers: bool,
    count: usize,
}

impl<'a> Stories<'a> {
    fn read(data: &'a [u8], index: usize, length: usize, budget: &mut Budget<'_>) -> Result<Self> {
        const INVALID: Error =
            Error::Malformed("The Word story index has invalid character positions.");
        let is_box = matches!(index, TEXT_BOXES | HEADER_TEXT_BOXES);
        // PlcftxbxTxt / PlcfHdrtxbxTxt have 22-byte FTXBXS records.
        // PlcffndTxt / PlcfendTxt / Plcfhdd have positions only.
        let stride = if is_box { 26 } else { 4 };
        if data.len() < 4 + stride || (data.len() - 4) % stride != 0 {
            return Err(INVALID);
        }
        let entries = (data.len() - 4) / stride;
        let (positions, boxes) = data.split_at((entries + 1) * 4);
        // The last text box is always spare. The last position of the other
        // indexes is undefined. In either case the penultimate position ends
        // the last usable story.
        let count = entries - 1;
        let last = u32le(positions, count * 4)? as usize;
        if u32le(positions, 0)? != 0 || last > length || (!is_box && last != length - 1) {
            return Err(INVALID);
        }
        let headers = index == HEADERS;
        let mut previous = 0;
        for i in 1..=count {
            budget.charge(stride)?;
            let end = u32le(positions, i * 4)? as usize;
            if end < previous || (!headers && end == previous) || end > last {
                return Err(INVALID);
            }
            previous = end;
        }
        Ok(Self {
            positions,
            boxes,
            headers,
            count,
        })
    }

    fn bounds(&self, ordinal: usize) -> Result<Option<(usize, usize)>> {
        // The first six header stories supply note separators, not headers.
        if self.headers && ordinal < 6 {
            return Ok(None);
        }
        if !self.boxes.is_empty() && u16le(self.boxes, ordinal * 22 + 8)? != 0 {
            return Ok(None);
        }
        let start = u32le(self.positions, ordinal * 4)? as usize;
        let mut end = u32le(self.positions, ordinal * 4 + 4)? as usize;
        if self.headers && end > start {
            end -= 1; // Per-story guard, following the content's paragraph mark.
        }
        Ok((end > start).then_some((start, end)))
    }
}

/// The piece table is in *logical* order. The underlying bytes need not be.
struct Pieces<'a> {
    word: &'a [u8],
    positions: &'a [u8],
    descriptors: &'a [u8],
    index: usize,
    paragraphs: tables::Paragraphs<'a>,
    property_groups: &'a [u8],
}

impl<'a> Pieces<'a> {
    fn read(
        header: &Header<'a>,
        mut clx: &'a [u8],
        expected: usize,
        paragraphs: tables::Paragraphs<'a>,
        budget: &mut Budget<'_>,
    ) -> Result<Self> {
        // Clx contains zero or more Prc formatting records and a single Pcdt.
        // Respect their sizes even when a property contains the byte 0x02.
        let groups = clx;
        while clx.first() == Some(&1) {
            let size = usize::from(u16le(clx, 1)?);
            if size > 0x3fa2 {
                return Err(BAD_PIECES);
            }
            budget.charge(3 + size)?;
            clx = clx.get(3 + size..).ok_or(BAD_PIECES)?;
        }
        if clx.first() != Some(&2) || u32le(clx, 1)? as usize != clx.len() - 5 {
            return Err(BAD_PIECES);
        }
        let table = &clx[5..];
        // PlcPcd is N+1 signed character positions, followed by N descriptors.
        if table.len() < 4 || (table.len() - 4) % 12 != 0 {
            return Err(BAD_PIECES);
        }
        let count = (table.len() - 4) / 12;
        let (positions, descriptors) = table.split_at((count + 1) * 4);
        if u32le(positions, 0)? != 0 || u32le(positions, count * 4)? as usize != expected {
            return Err(BAD_LENGTH);
        }
        let pieces = Pieces {
            word: header.word,
            positions,
            descriptors,
            index: 0,
            paragraphs,
            property_groups: &groups[..groups.len() - clx.len()],
        };
        // Validate even the ranges skipped by the output policy. No partial
        // result can escape after a later descriptor fails validation.
        for i in 0..count {
            budget.charge(12)?;
            let (start, end, offset, width) = pieces.location(i)?;
            if start >= end || end > expected || offset < header.header_end {
                return Err(BAD_PIECES);
            }
            let bytes = (end - start).checked_mul(width).ok_or(BAD_PIECES)?;
            range(header.word, offset, bytes)?;
        }
        Ok(pieces)
    }

    fn location(&self, i: usize) -> Result<(usize, usize, usize, usize)> {
        let start = u32le(self.positions, i * 4)? as usize;
        let end = u32le(self.positions, i * 4 + 4)? as usize;
        let encoded = u32le(self.descriptors, i * 8 + 2)?;
        let offset = (encoded & 0x3fff_ffff) as usize;
        // FcCompressed.fc encodes twice the byte offset for one-byte pieces.
        if encoded & 0x4000_0000 != 0 {
            if offset & 1 != 0 {
                return Err(BAD_PIECES);
            }
            Ok((start, end, offset / 2, 1))
        } else {
            Ok((start, end, offset, 2))
        }
    }

    fn emit(
        &mut self,
        from: usize,
        to: usize,
        text: &mut Text,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        text.boundary(budget)?;
        self.emit_range(from, to, text, budget)
    }

    fn emit_range(
        &mut self,
        mut from: usize,
        to: usize,
        text: &mut Text,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        while from < to {
            budget.charge(12)?;
            let (start, end, offset, width) = self.location(self.index)?;
            if from >= end {
                self.index += 1;
                continue;
            }
            // read() verified that the full piece fits. This story may need
            // only a suffix, a prefix or a middle section of that piece.
            let stop = to.min(end);
            let skip = from.checked_sub(start).ok_or(BAD_PIECES)?;
            let physical = offset + skip * width;
            let run = tables::Run {
                word: self.word,
                bytes: range(self.word, physical, (stop - from) * width)?,
                start: physical,
                width,
                modifier: u16le(self.descriptors, self.index * 8 + 6)?,
                property_groups: self.property_groups,
            };
            self.paragraphs.emit(run, text, budget)?;
            from = stop;
            if stop == end {
                self.index += 1;
            }
        }
        Ok(())
    }
}

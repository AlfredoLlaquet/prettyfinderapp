//! Shared decoding and conversion rules. See docs/encodings.md for the source
//! of each mapping and the distinction between a text piece and a story.

use crate::{Budget, Document, Error, Format, Result};

mod japanese;
mod tables;
#[cfg(test)]
mod tests;

const FIELD_LIMIT: usize = 64;
const DAMAGED_FIELD: &str =
    "Some field markers do not match. The text around those fields may be incomplete.";
const INVALID_UTF16: &str =
    "An unpaired UTF-16 surrogate was replaced with the Unicode replacement character.";
const READING_ORDER: &str =
    "AcWrd2Tx kept the stored order of Arabic or Hebrew text. Older files may store letters in display order.";
const OUTPUT_LIMIT: Error = Error::Limit("The converted text exceeds the output limit.");

/// A field result inside an instruction is still part of the outer instruction.
/// Count the active instructions so each input character takes constant work.
#[derive(Debug)]
struct Fields {
    in_instruction: [bool; FIELD_LIMIT],
    depth: usize,
    instructions: usize,
}

impl Fields {
    fn new() -> Self {
        Self {
            in_instruction: [false; FIELD_LIMIT],
            depth: 0,
            instructions: 0,
        }
    }

    /// MS-DOC §2.8.25. Return false for a stray or duplicated marker.
    fn marker(&mut self, marker: char) -> Result<bool> {
        if marker == '\u{13}' {
            let frame = self.in_instruction.get_mut(self.depth).ok_or(Error::Limit(
                "The document nests fields more than 64 levels deep.",
            ))?;
            *frame = true;
            self.depth += 1;
            self.instructions += 1;
            return Ok(true);
        }
        let Some(top) = self.depth.checked_sub(1) else {
            return Ok(false);
        };
        let instruction = &mut self.in_instruction[top];
        if *instruction {
            *instruction = false;
            self.instructions -= 1;
        } else if marker == '\u{14}' {
            return Ok(false);
        }
        if marker == '\u{15}' {
            self.depth = top;
        }
        Ok(true)
    }
}

/// One instance per document. No state is shared between concurrent extractions.
pub(crate) struct Text {
    document: Document,
    fields: Fields,
    high_surrogate: Option<u16>,
    after_carriage_return: bool,
    separate_next_story: bool,
}

impl Text {
    pub(crate) fn new(format: Format) -> Self {
        Self {
            document: Document {
                format,
                text: String::new(),
                warnings: Vec::new(),
            },
            fields: Fields::new(),
            high_surrogate: None,
            after_carriage_return: false,
            separate_next_story: false,
        }
    }

    pub(crate) fn warn(&mut self, message: &'static str) {
        // Only a fixed set of messages can occur, regardless of document size.
        if !self.document.warnings.contains(&message) {
            self.document.warnings.push(message);
        }
    }

    /// Each byte is one character under MS-DOC §2.9.73, even in a localized file.
    pub(crate) fn compressed(&mut self, bytes: &[u8], budget: &mut Budget<'_>) -> Result<()> {
        if !bytes.is_empty() {
            self.flush_surrogate(budget)?;
        }
        for chunk in bytes.chunks(4096) {
            budget.charge(chunk.len())?;
            for &byte in chunk {
                self.character(compressed_character(byte), budget)?;
            }
        }
        Ok(())
    }

    /// The caller has already selected a code page from the file's metadata.
    pub(crate) fn legacy(
        &mut self,
        bytes: &[u8],
        code_page: u16,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        let table = tables::upper_half(code_page).ok_or(Error::Unsupported(
            "AcWrd2Tx cannot decode the character set selected for this document.",
        ))?;
        let mut check_order = matches!(code_page, 862 | 864 | 1255 | 1256);
        if !bytes.is_empty() {
            self.flush_surrogate(budget)?;
        }
        for chunk in bytes.chunks(4096) {
            budget.charge(chunk.len())?;
            for &byte in chunk {
                let mut value = legacy_character(code_page, table, byte);
                if check_order && !value.is_ascii() {
                    self.warn(READING_ORDER);
                    check_order = false;
                }
                if value == char::REPLACEMENT_CHARACTER {
                    self.warn("The selected code page leaves some bytes undefined. Each appears as a Unicode replacement character.");
                } else if code_page == 10000 && byte == 0xdb {
                    if self.document.format == Format::Mac {
                        value = '¤';
                        self.warn("An older Mac Roman currency sign may represent a euro sign on newer systems.");
                    } else {
                        self.warn("A Mac Roman euro sign may represent a currency sign from an older system.");
                    }
                }
                self.character(value, budget)?;
            }
        }
        Ok(())
    }

    /// Keep a Macintosh symbol under the same output limits as the surrounding text.
    pub(crate) fn mac_glyph(&mut self, value: char, budget: &mut Budget<'_>) -> Result<()> {
        if value == char::REPLACEMENT_CHARACTER {
            self.warn("AcWrd2Tx could not identify some Macintosh symbols. It used a replacement character for each one.");
        }
        self.character(value, budget)
    }

    /// A pair of surrogates may straddle adjacent UTF-16 pieces in a single story.
    pub(crate) fn utf16(
        &mut self,
        units: impl IntoIterator<Item = u16>,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        for unit in units {
            budget.charge(2)?;
            if let Some(high) = self.high_surrogate.take() {
                if (0xdc00..=0xdfff).contains(&unit) {
                    let offset = (u32::from(high - 0xd800) << 10) | u32::from(unit - 0xdc00);
                    let value = char::from_u32(0x10000 + offset).ok_or(Error::Internal)?;
                    self.character(value, budget)?;
                    continue;
                }
                self.broken_surrogate(budget)?;
            }
            match unit {
                0xd800..=0xdbff => self.high_surrogate = Some(unit),
                0xdc00..=0xdfff => self.broken_surrogate(budget)?,
                _ => self.character(char::from_u32(unit.into()).ok_or(Error::Internal)?, budget)?,
            }
        }
        Ok(())
    }

    fn broken_surrogate(&mut self, budget: &mut Budget<'_>) -> Result<()> {
        self.warn(INVALID_UTF16);
        self.character(char::REPLACEMENT_CHARACTER, budget)
    }

    fn flush_surrogate(&mut self, budget: &mut Budget<'_>) -> Result<()> {
        if self.high_surrogate.take().is_some() {
            self.broken_surrogate(budget)?;
        }
        Ok(())
    }

    /// Finish a logical part such as the main document or the footnotes.
    /// Wait for actual text before adding any separator.
    pub(crate) fn boundary(&mut self, budget: &mut Budget<'_>) -> Result<()> {
        self.flush_surrogate(budget)?;
        if self.fields.depth != 0 {
            self.warn(DAMAGED_FIELD);
            self.fields = Fields::new();
        }
        self.after_carriage_return = false;
        self.separate_next_story =
            !self.document.text.is_empty() && !self.document.text.ends_with('\n');
        Ok(())
    }

    pub(crate) fn finish(mut self, budget: &mut Budget<'_>) -> Result<Document> {
        self.boundary(budget)?;
        Ok(self.document)
    }

    fn character(&mut self, value: char, budget: &mut Budget<'_>) -> Result<()> {
        let format = self.document.format;
        if matches!(
            format,
            Format::Windows | Format::Os2 | Format::Xenix | Format::Dos
        ) {
            let previous_return = self.after_carriage_return;
            self.after_carriage_return = value == '\r';
            if previous_return && value == '\n' {
                return Ok(());
            }
        }
        if matches!(value, '\u{13}'..='\u{15}')
            && !matches!(format, Format::Xenix | Format::Dos | Format::Mac)
        {
            if !self.fields.marker(value)? {
                self.warn(DAMAGED_FIELD);
            }
            return Ok(());
        }
        if self.fields.instructions != 0 {
            return Ok(());
        }

        let converted = match value {
            '\u{1}'..='\u{5}' | '\u{8}' => return Ok(()), // pictures and reference marks
            '\u{6}' if format == Format::Mac => '\\',
            '\u{7}' | '\t' => '\t',
            '\n'..='\u{e}' => '\n',
            '\u{1e}' => '\u{2011}',
            '\u{1f}' => '\u{ad}',
            c if c < ' ' || c == '\u{7f}' => {
                self.warn("AcWrd2Tx omitted an unrecognized control character.");
                return Ok(());
            }
            '\u{80}'..='\u{9f}' => {
                self.warn("The document contains control characters that may have depended on a particular text encoding.");
                value
            }
            '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}' => {
                self.warn("The document uses private Unicode characters. Their appearance may depend on the original font.");
                value
            }
            _ => value,
        };
        if self.separate_next_story {
            self.append('\n', budget)?;
            self.separate_next_story = false;
        }
        self.append(converted, budget)
    }

    fn append(&mut self, value: char, budget: &mut Budget<'_>) -> Result<()> {
        let output = &mut self.document.text;
        let needed = output
            .len()
            .checked_add(value.len_utf8())
            .ok_or(OUTPUT_LIMIT)?;
        if needed > budget.output_limit() {
            return Err(OUTPUT_LIMIT);
        }
        if needed > output.capacity() {
            // Reserve in geometric steps and charge the full new buffer, including
            // room for the previous contents while the allocator copies them.
            let capacity = output
                .capacity()
                .saturating_mul(2)
                .max(8)
                .min(budget.output_limit());
            budget.allocate(capacity)?;
            output
                .try_reserve_exact(capacity - output.len())
                .map_err(|_| Error::Limit("There is not enough memory for the extracted text."))?;
        }
        output.push(value);
        Ok(())
    }
}

fn legacy_character(code_page: u16, table: &[u16; 128], byte: u8) -> char {
    match byte {
        0x25 if code_page == 864 => '\u{66a}',
        0..=127 => char::from(byte),
        _ => char::from_u32(u32::from(table[usize::from(byte - 128)]))
            .unwrap_or(char::REPLACEMENT_CHARACTER),
    }
}

/// One Microsoft code page 932 character. In a double-byte character, the
/// lead byte occupies the high eight bits. The caller handles missing values.
pub(crate) fn cp932(unit: u16) -> Option<char> {
    let [lead, trail] = unit.to_be_bytes();
    if lead == 0 {
        return match trail {
            0x00..=0x7f => Some(char::from(trail)),
            0xa1..=0xdf => char::from_u32(0xff61 + u32::from(trail - 0xa1)),
            _ => None,
        };
    }
    let index = usize::from(trail.checked_sub(0x40)?);
    let value = *japanese::row(lead)?.get(index)?;
    if value == 0 {
        return None;
    }
    char::from_u32(u32::from(value))
}

fn compressed_character(byte: u8) -> char {
    // Word specifies exactly 24 exceptions to the byte's Unicode value.
    // In particular, 80, 8E and 9E do not have their Windows-1252 assignments.
    const C1: [char; 32] = [
        '\u{80}', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}',
        '\u{8e}', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ',
        '\u{9d}', '\u{9e}', 'Ÿ',
    ];
    match byte {
        0x80..=0x9f => C1[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
}

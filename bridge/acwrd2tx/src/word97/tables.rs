//! Word uses 0x07 both after a cell and after a row. A nested table uses
//! paragraph marks for both. MS-DOC §§2.4.3 and 2.6.2 identify the flags
//! that distinguish them. We only change separators, never select text here.

use crate::bytes::{range, u16le, u32le};
use crate::cfb::Compound;
use crate::text::Text;
use crate::{Budget, Error, Result};
use std::cell::OnceCell;

const UNCERTAIN: &str =
    "AcWrd2Tx could not verify some paragraph formatting. Table rows or cells may run together.";
const INVALID: Error = Error::Malformed(UNCERTAIN);

/// The offsets in PlcBtePapx and in each 512-byte PapxFkp are physical
/// byte positions. Look up the active marker even when an edit moved it.
pub(super) struct Paragraphs<'a> {
    index: &'a [u8],
    pages: usize,
    container: Option<&'a Compound<'a>>,
    data: OnceCell<Vec<u8>>,
}

impl<'a> Paragraphs<'a> {
    pub(super) fn read(
        record: Result<&'a [u8]>,
        container: Option<&'a Compound<'a>>,
        budget: &mut Budget<'_>,
        text: &mut Text,
    ) -> Result<Self> {
        let empty = Self {
            index: &[],
            pages: 0,
            container,
            data: OnceCell::new(),
        };
        if let Ok(index) = record {
            if index.is_empty() {
                return Ok(empty);
            }
            if index.len() % 8 == 4 && index.len() >= 12 {
                let pages = index.len() / 8;
                let mut previous = u32le(index, 0)?;
                for i in 1..=pages {
                    budget.charge(8)?;
                    let next = u32le(index, 4 * i)?;
                    if previous >= next {
                        text.warn(UNCERTAIN);
                        return Ok(empty);
                    }
                    previous = next;
                }
                return Ok(Self {
                    index,
                    pages,
                    ..empty
                });
            }
        }
        text.warn(UNCERTAIN);
        Ok(empty)
    }

    fn properties(
        &self,
        word: &[u8],
        end: usize,
        marker: u8,
        budget: &mut Budget<'_>,
    ) -> Result<Flags> {
        if self.pages == 0 {
            return Ok(Flags::default());
        }
        // Search for the first page whose upper bound includes this
        // paragraph end. An end position is one byte past the marker.
        let (mut low, mut high) = (0, self.pages);
        while low < high {
            budget.charge(4)?;
            let middle = (low + high) / 2;
            if (u32le(self.index, 4 * (middle + 1))? as usize) < end {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        if low == self.pages || end <= u32le(self.index, 4 * low)? as usize {
            return Err(INVALID);
        }
        let number = u32le(self.index, 4 * (self.pages + 1 + low))? & 0x003f_ffff;
        let page = range(word, number as usize * 512, 512)?;
        let count = usize::from(page[511]);
        if !(1..=29).contains(&count) {
            return Err(INVALID);
        }
        budget.charge(4 * (count + 1))?;
        let mut previous = u32le(page, 0)? as usize;
        let mut found = None;
        for i in 0..count {
            let next = u32le(page, 4 * (i + 1))? as usize;
            if next <= previous {
                return Err(INVALID);
            }
            if next == end {
                found = Some(i);
            }
            previous = next;
        }
        // A literal carriage return inside a run has no paragraph properties
        // of its own. For instance, the object at offset 9396 in the original
        // Sembiance sample 14 precedes such a return in a longer paragraph.
        if found.is_none() && marker == 13 && end > u32le(page, 0)? as usize && end < previous {
            return Ok(Flags {
                literal_return: true,
                ..Flags::default()
            });
        }
        let offsets = 4 * (count + 1);
        let location = 2 * usize::from(page[offsets + 13 * found.ok_or(INVALID)?]);
        if location == 0 {
            return Ok(Flags::default());
        }
        if location < offsets + 13 * count {
            return Err(INVALID);
        }
        // PapxInFkp has two length encodings. Neither count includes
        // the page's final byte. Skip the two-byte style identifier.
        let lengths = &page[..511];
        let count = usize::from(lengths[location]);
        let (begin, size) = if count == 0 {
            let words = *lengths.get(location + 1).ok_or(INVALID)?;
            (location + 2, 2 * usize::from(words))
        } else {
            (location + 1, 2 * count - 1)
        };
        let paragraph = range(lengths, begin, size)?;
        let properties = paragraph.get(2..).ok_or(INVALID)?;
        if properties.starts_with(&[0x46, 0x66]) {
            // In a formatting page this must be the only property and the
            // style must be zero. Other data may contain unrelated pictures.
            if properties.len() != 6 || u16le(paragraph, 0)? != 0 {
                return Err(INVALID);
            }
            if self.data.get().is_none() {
                let bytes = self.container.ok_or(INVALID)?.stream("Data", budget)?;
                self.data.set(bytes).map_err(|_| Error::Internal)?;
            }
            let data = self.data.get().ok_or(Error::Internal)?;
            return external(data, u32le(properties, 2)? as usize, budget);
        }
        Flags::read(properties, budget)
    }

    pub(super) fn emit(
        &self,
        piece: Run<'_>,
        text: &mut Text,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        if self.pages == 0 && piece.modifier == 0 {
            return piece.plain(piece.bytes, text, budget);
        }
        let mut changes = None;
        let mut start = 0;
        for (i, unit) in piece.bytes.chunks_exact(piece.width).enumerate() {
            if i % 4096 == 0 {
                budget.charge(4096.min(piece.bytes.len() / piece.width - i))?;
            }
            let marker = unit[0];
            if !matches!(marker, 7 | 13) || (piece.width == 2 && unit[1] != 0) {
                continue;
            }
            let offset = i * piece.width;
            let edit = match changes {
                Some(flags) => flags,
                None => {
                    let flags = optional(piece.edits(budget), text)?;
                    changes = Some(flags);
                    flags
                }
            };
            let original = optional(
                self.properties(
                    piece.word,
                    piece.start + offset + piece.width,
                    marker,
                    budget,
                ),
                text,
            )?;
            if let (Some(flags), Some(edit)) = (original, edit) {
                let replacement = flags.separator(marker, edit);
                if replacement != marker {
                    piece.plain(&piece.bytes[start..offset], text, budget)?;
                    text.utf16([u16::from(replacement)], budget)?;
                    start = offset + piece.width;
                }
            }
        }
        piece.plain(&piece.bytes[start..], text, budget)
    }
}

/// Formatting is optional. Only a bad formatting record can be ignored.
/// Cancellation, exhausted budgets and failures reading actual text are fatal.
fn optional(flags: Result<Flags>, text: &mut Text) -> Result<Option<Flags>> {
    match flags {
        Ok(value) => Ok(Some(value)),
        Err(Error::Malformed(_)) => {
            text.warn(UNCERTAIN);
            Ok(None)
        }
        Err(other) => Err(other),
    }
}

pub(super) struct Run<'a> {
    pub word: &'a [u8],
    pub bytes: &'a [u8],
    pub start: usize,
    pub width: usize,
    pub modifier: u16,
    pub property_groups: &'a [u8],
}

impl Run<'_> {
    fn plain(&self, bytes: &[u8], text: &mut Text, budget: &mut Budget<'_>) -> Result<()> {
        if self.width == 1 {
            text.compressed(bytes, budget)
        } else {
            text.utf16(
                bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]])),
                budget,
            )
        }
    }

    fn edits(&self, budget: &mut Budget<'_>) -> Result<Flags> {
        // Prm0 holds one property directly. Prm1 names a zero-based group
        // in Clx, already checked when the piece table was read.
        if self.modifier & 1 == 0 {
            let mut flags = Flags::default();
            if (self.modifier >> 1) & 127 == 0x19 {
                flags.row = Some(boolean((self.modifier >> 8) as u8)?);
            }
            return Ok(flags);
        }
        let mut groups = self.property_groups;
        for index in 0..=self.modifier >> 1 {
            budget.charge(3)?;
            let length = usize::from(u16le(groups, 1)?);
            let properties = range(groups, 3, length)?;
            if index == self.modifier >> 1 {
                return Flags::read(properties, budget);
            }
            groups = &groups[3 + length..];
        }
        Err(INVALID)
    }
}

// MS-DOC §2.6.2 sprmPHugePapx and PrcData. A reference supplies properties,
// never text. Refuse a repeated or excessively long chain without recursion.
fn external(data: &[u8], mut at: usize, budget: &mut Budget<'_>) -> Result<Flags> {
    let mut seen = [0; 16];
    for depth in 0..seen.len() {
        budget.charge(16)?;
        if seen[..depth].contains(&at) {
            return Err(INVALID);
        }
        seen[depth] = at;
        let size = usize::from(u16le(data, at)?);
        if !(10..=0x3fa2).contains(&size) {
            return Err(INVALID);
        }
        let properties = range(data, at.checked_add(2).ok_or(INVALID)?, size)?;
        if !properties.starts_with(&[0x46, 0x66]) {
            return Flags::read(properties, budget);
        }
        at = u32le(properties, 2)? as usize;
    }
    Err(INVALID)
}

fn boolean(value: u8) -> Result<bool> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(INVALID),
    }
}

#[derive(Clone, Copy, Default)]
struct Flags {
    literal_return: bool,
    row: Option<bool>,
    inner_cell: Option<bool>,
    inner_row: Option<bool>,
}

impl Flags {
    fn read(mut data: &[u8], budget: &mut Budget<'_>) -> Result<Self> {
        let mut flags = Self::default();
        budget.charge(data.len())?;
        while !data.is_empty() {
            // Skip each entire operand. A byte sequence resembling a row
            // flag inside a border, a tab stop or a column width is data.
            let code = u16le(data, 0)?;
            let first = *data.get(2).ok_or(INVALID)?;
            let size = match code >> 13 {
                0 | 1 => 1,
                2 | 4 | 5 => 2,
                3 => 4,
                7 => 3,
                6 if code == 0xd608 => {
                    let bytes = u16le(data, 2)?;
                    if bytes < 2 {
                        return Err(INVALID);
                    }
                    1 + usize::from(bytes)
                }
                6 if code == 0xc615 && first == 255 => return Err(INVALID),
                _ => 1 + usize::from(first),
            };
            match code {
                0x2417 => flags.row = Some(boolean(first)?),
                0x244b => flags.inner_cell = Some(boolean(first)?),
                0x244c => flags.inner_row = Some(boolean(first)?),
                // Use the inline copy after sprmPTableProps. The only
                // sprmPHugePapx we can follow is at the start of a page
                // property list or the start of a referenced record.
                0x6646 => return Err(INVALID),
                _ => {}
            }
            data = data.get(2 + size..).ok_or(INVALID)?;
        }
        Ok(flags)
    }

    fn separator(self, marker: u8, edit: Self) -> u8 {
        match marker {
            13 if self.literal_return => 13,
            7 if edit.row.or(self.row) == Some(true) => 13,
            13 if edit.inner_row.or(self.inner_row) == Some(true) => 13,
            13 if edit.inner_cell.or(self.inner_cell) == Some(true) => 7,
            _ => marker,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_paragraphs_obey_record_sizes_and_ignore_unused_bytes() {
        let data = [
            11, 0, 5, 0xc6, 5, 0, 0x17, 0x24, 0, 0, 0x17, 0x24, 1, 0x17, 0x24, 0,
        ];
        let mut budget = Budget::default();
        assert_eq!(external(&data, 0, &mut budget).unwrap().row, Some(true));
        for n in 0..13 {
            assert!(external(&data[..n], 0, &mut budget).is_err());
        }
        for low in [0, 1, 8, 9] {
            let mut short = data;
            short[0] = low;
            assert!(external(&short, 0, &mut budget).is_err());
        }
        let mut cycle = data;
        cycle[2..8].copy_from_slice(&[0x46, 0x66, 0, 0, 0, 0]);
        assert!(external(&cycle, 0, &mut budget).is_err());
        budget.remaining.work = 15;
        assert!(matches!(
            external(&data, 0, &mut budget),
            Err(Error::Limit(_))
        ));
    }
}

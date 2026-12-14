//! Word 6 stores cell and row endings as byte 7. A paragraph containing
//! just that byte can be an empty cell. The paragraph properties distinguish
//! the two cases. See docs/word6-research.md for the examples.

use super::{formatting, Encoding, BAD_PIECES, PARAGRAPH_DESCRIPTOR_SIZE};
use crate::bytes::{range, u16le};
use crate::text::Text;
use crate::{Budget, Error, Result};

const UNCERTAIN: &str =
    "AcWrd2Tx could not verify some Word 6 or Word 95 table formatting. Rows may run together.";

#[derive(Clone, Copy, Default)]
pub(super) struct Edits<'a> {
    pub groups: &'a [u8],
    pub modifier: u16,
}

impl Edits<'_> {
    // When a fast save changes the properties of a piece, trust the original
    // row flag only if the change is known to affect something else.
    fn preserves_rows(self, budget: &mut Budget<'_>) -> Result<bool> {
        if self.modifier & 1 == 0 {
            return Ok(self.modifier == 0);
        }
        let mut groups = self.groups;
        for index in 0..=self.modifier >> 1 {
            budget.charge(3)?;
            let length = usize::from(u16le(groups, 1)?);
            let properties = range(groups, 3, length)?;
            if index == self.modifier >> 1 {
                // A section property alone leaves table paragraphs unchanged.
                return Ok(matches!(properties, [153, _]));
            }
            groups = groups.get(3 + length..).ok_or(BAD_PIECES)?;
        }
        Err(BAD_PIECES)
    }
}

impl Encoding<'_> {
    pub(super) fn append_table_rows(
        &self,
        text: &mut Text,
        bytes: &[u8],
        offset: usize,
        edits: Edits<'_>,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        if self.paragraphs == Some(&[]) {
            return self.single_byte(text, bytes, offset, budget);
        }
        let mut start = 0;
        let mut checked_edits = false;
        for (index, &byte) in bytes.iter().enumerate() {
            if index % 4096 == 0 {
                budget.charge(4096.min(bytes.len() - index))?;
            }
            if byte != 7 {
                continue;
            }
            if !checked_edits {
                if !edits.preserves_rows(budget)? {
                    text.warn(UNCERTAIN);
                    break;
                }
                checked_edits = true;
            }
            match self.row_end(offset + index, budget) {
                Ok(true) => {
                    self.single_byte(text, &bytes[start..index], offset + start, budget)?;
                    text.utf16([13], budget)?;
                    start = index + 1;
                }
                Ok(false) => {}
                Err(Error::Malformed(_)) => text.warn(UNCERTAIN),
                Err(other) => return Err(other),
            }
        }
        self.single_byte(text, &bytes[start..], offset + start, budget)
    }

    fn row_end(&self, offset: usize, budget: &mut Budget<'_>) -> Result<bool> {
        let pages = self.paragraphs.ok_or(Error::Malformed(UNCERTAIN))?;
        let (start, end, record) =
            formatting(self.word, pages, offset, PARAGRAPH_DESCRIPTOR_SIZE, budget)?;
        if end != offset + 1 {
            return Err(Error::Malformed(UNCERTAIN));
        }
        let Some((&words, bytes)) = record.split_first() else {
            return Ok(false);
        };
        // The size counts two-byte words, including a two-byte style number.
        // Match only the leading pair of flags, never bytes inside an operand.
        let paragraph = range(bytes, 0, usize::from(words) * 2)?;
        let properties = paragraph.get(2..).ok_or(Error::Malformed(UNCERTAIN))?;
        Ok(start == offset && properties.starts_with(&[24, 1, 25, 1]))
    }
}

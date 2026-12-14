//! Direct deletion flags in character formatting pages. MS-DOC §§2.4.6.2
//! and 2.6.1. This is a notice about stored formatting, not a reconstruction
//! of the final view. Styles and edits can still override the original flag.
use super::*;

pub(super) fn marked(word: &[u8], index: &[u8], budget: &mut Budget<'_>) -> Result<bool> {
    if index.len() < 12 || index.len() % 8 != 4 {
        return Ok(false);
    }
    let count = index.len() / 8;
    for i in 0..count {
        budget.charge(12)?;
        let number = u32le(index, 4 * (count + 1 + i))? & 0x003f_ffff;
        let Ok(page) = range(word, number as usize * 512, 512) else {
            continue;
        };
        let runs = usize::from(page[511]);
        if !(1..=101).contains(&runs) {
            continue;
        }
        let start = u32le(index, i * 4)?;
        let end = u32le(index, i * 4 + 4)?;
        if start >= end
            || end as usize > word.len()
            || u32le(page, 0)? != start
            || u32le(page, 4 * runs)? != end
        {
            continue;
        }
        budget.charge(512)?;
        let offsets = 4 * (runs + 1);
        for run in 0..runs {
            let at = usize::from(page[offsets + run]) * 2;
            if at < offsets + runs || at + 4 > 511 {
                continue;
            }
            // Accept only an explicit first property, never a similar
            // sequence inside a longer operand or outside this record.
            let size = usize::from(page[at]);
            if size >= 3 && at + 1 + size <= 511 && page[at + 1..at + 4] == [0, 8, 1] {
                let left = u32le(page, 4 * run)?;
                let right = u32le(page, 4 * (run + 1))?;
                if start <= left && left < right && right <= end {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

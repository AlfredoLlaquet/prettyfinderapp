//! Windows and OS/2 use a carriage return followed by byte 7 for both
//! kinds of table boundary. Only paragraph properties distinguish rows.
use super::BAD_RANGE;
use crate::bytes::{range, u16le, u32le};
use crate::text::Text;
use crate::{Budget, Error, Result};
use std::borrow::Cow;

const UNCERTAIN: &str =
    "AcWrd2Tx could not verify some table boundaries. Tabs may replace row endings.";
const INVALID: Error = Error::Malformed(UNCERTAIN);

pub(super) fn separate<'a>(
    data: &[u8],
    stories: Cow<'a, [u8]>,
    lengths: &mut [usize; 5],
    pieces: &[u8],
    text: &mut Text,
    budget: &mut Budget<'_>,
) -> Result<Cow<'a, [u8]>> {
    // The caller has checked the sum. Ignore markers in macros and comments.
    let printable = lengths[0] + lengths[1] + lengths[2];
    let mut found = false;
    for chunk in stories.get(..printable).ok_or(BAD_RANGE)?.chunks(4096) {
        budget.charge(chunk.len())?;
        if chunk.contains(&7) {
            found = true;
            break;
        }
    }
    if !found {
        return Ok(stories);
    }

    // Collapse each pair to one separator. Retain the original positions
    // for formatting lookups and adjust only the affected story lengths.
    let mut bytes = match stories {
        Cow::Owned(bytes) => bytes,
        Cow::Borrowed(source) => {
            budget.allocate(source.len())?;
            let mut copy = Vec::new();
            copy.try_reserve_exact(source.len()).map_err(|_| {
                Error::Limit("There is not enough memory to separate the table rows.")
            })?;
            for chunk in source.chunks(4096) {
                budget.charge(chunk.len())?;
                copy.extend_from_slice(chunk);
            }
            copy
        }
    };
    let (mut read, mut write) = (0, 0);
    for length in &mut lengths[..3] {
        let start = write;
        let end = read + *length;
        for index in read..end {
            if (index - read) % 4096 == 0 {
                budget.charge(4096.min(end - index))?;
            }
            if bytes[index] == 7 && write > start && bytes[write - 1] == b'\r' {
                bytes[write - 1] = match row(data, pieces, index + 1, budget) {
                    Ok(true) => b'\n',
                    Ok(false) => b'\t',
                    Err(Error::Malformed(_)) => {
                        text.warn(UNCERTAIN);
                        b'\t'
                    }
                    Err(error) => return Err(error),
                };
            } else {
                bytes[write] = bytes[index];
                write += 1;
            }
        }
        *length = write - start;
        read = end;
    }
    if write < read {
        for start in (read..bytes.len()).step_by(4096) {
            let end = bytes.len().min(start + 4096);
            budget.charge(end - start)?;
            bytes.copy_within(start..end, write);
            write += end - start;
        }
        bytes.truncate(write);
    }
    Ok(Cow::Owned(bytes))
}

// Return the file position immediately after an active mark. The arrays
// have already passed the checks needed to assemble the current text.
fn physical_end(pieces: &[u8], end: usize, budget: &mut Budget<'_>) -> Result<usize> {
    if pieces.is_empty() {
        return Ok(384 + end);
    }
    let count = (pieces.len() - 4) / 12;
    let (mut low, mut high) = (0, count);
    while low < high {
        budget.charge(4)?;
        let middle = (low + high) / 2;
        if (u32le(pieces, 4 * (middle + 1))? as usize) < end {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let descriptor = 4 * (count + 1) + low * 8;
    // The samples do not establish how a formatting edit on a cell mark
    // changes an earlier row flag.
    if u16le(pieces, descriptor + 6)? != 0 {
        return Err(INVALID);
    }
    let offset = u32le(pieces, descriptor + 2)? as usize;
    Ok(offset + (end - u32le(pieces, 4 * low)? as usize))
}

fn row(data: &[u8], pieces: &[u8], end: usize, budget: &mut Budget<'_>) -> Result<bool> {
    let end = physical_end(pieces, end, budget)?;
    let table = range(
        data,
        u32le(data, 166)? as usize,
        usize::from(u16le(data, 170)?),
    )?;
    if table.len() < 10 || table.len() % 6 != 4 {
        return Err(INVALID);
    }
    let count = (table.len() - 4) / 6;
    if end <= u32le(table, 0)? as usize || end > u32le(table, count * 4)? as usize {
        return Err(INVALID);
    }
    let numbers = &table[4 * (count + 1)..];
    // In one Word 2.x layout the index names just the first of a
    // consecutive set of pages. Both copies of that number must agree.
    let consecutive = count == 1 && u16le(data, 2)? == 45 && u16le(data, 0x144)? > 1;
    let pages = if consecutive {
        if u16le(numbers, 0)? != u16le(data, 0x140)? {
            return Err(INVALID);
        }
        usize::from(u16le(data, 0x144)?)
    } else {
        count
    };
    let (mut low, mut high) = (0, pages);
    while low < high {
        budget.charge(16)?;
        let middle = (low + high) / 2;
        let number = if consecutive {
            usize::from(u16le(numbers, 0)?) + middle
        } else {
            usize::from(u16le(numbers, 2 * middle)?)
        };
        let page = range(data, number * 512, 512)?;
        let runs = usize::from(page[511]);
        if !(1..=101).contains(&runs) || number == 0 {
            return Err(INVALID);
        }
        if end <= u32le(page, 0)? as usize {
            high = middle;
        } else if end > u32le(page, 4 * runs)? as usize {
            low = middle + 1;
        } else {
            budget.charge(512)?;
            return row_flag(page, runs, end);
        }
    }
    Err(INVALID)
}

fn row_flag(page: &[u8], runs: usize, end: usize) -> Result<bool> {
    let offsets = 4 * (runs + 1);
    let mut previous = u32le(page, 0)? as usize;
    let mut location = 0;
    for index in 0..runs {
        let next = u32le(page, 4 * (index + 1))? as usize;
        if next <= previous {
            return Err(INVALID);
        }
        if next == end {
            location = 2 * usize::from(page[offsets + index]);
        }
        previous = next;
    }
    if location < offsets + runs {
        return Err(INVALID);
    }
    let length = 2 * usize::from(page[location]);
    let record = range(&page[..511], location + 1, length)?;
    // Skip the style number and six bytes of paragraph measurements.
    // Recognize only the operations seen before the table flag. A number
    // inside an indentation value or list of tab stops is not an operation.
    let mut changes = record.get(7..).ok_or(INVALID)?;
    loop {
        changes = match changes {
            [24, 1, 25, 1, ..] => return Ok(true),
            [24, 1, 25, ..] => return Err(INVALID),
            [24, 1, ..] => return Ok(false),
            [5 | 29, _, rest @ ..] => rest,
            [16 | 17 | 19..=22, _, _, rest @ ..] => rest,
            [15, size, rest @ ..] => rest.get(usize::from(*size)..).ok_or(INVALID)?,
            _ => return Err(INVALID),
        };
    }
}

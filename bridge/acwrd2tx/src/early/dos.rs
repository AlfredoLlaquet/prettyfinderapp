//! Some DOS, SCO and Microsoft Write documents share the first fourteen bytes.
//! See docs/dos.md for evidence that distinguishes the layouts.
use super::{require_ascii, BAD_RANGE, UNKNOWN_ENCODING};
use crate::bytes::{range, u16le, u32le};
use crate::text::Text;
use crate::{Budget, Document, Error, Format, Result};

const AMBIGUOUS: Error = Error::Unsupported(
    "The header does not reliably distinguish Word for DOS or SCO Xenix from Write or another file type.",
);
const BAD_FORMATTING: Error =
    Error::Malformed("The character or paragraph records do not confirm the stored text range.");

pub(super) fn read(data: &[u8], budget: &mut Budget<'_>) -> Result<Document> {
    let header = range(data, 0, 128)?;
    if !header.starts_with(b"\x31\xbe\0\0\0\xab\0\0\0\0\0\0\0\0") {
        return Err(AMBIGUOUS);
    }
    let version = header[116];
    if !matches!(version, 0 | 4 | 5 | 7) || header[117] & 2 != 0 {
        return Err(Error::Unsupported(
            "This Word version or autosave layout is unverified.",
        ));
    }
    let style = &header[30..96];
    let length = style.iter().position(|&b| b == 0).ok_or(AMBIGUOUS)?;
    let name = &style[..length];
    if !name.iter().all(|&b| (32..=126).contains(&b)) || style[length..].iter().any(|&b| b != 0) {
        return Err(AMBIGUOUS);
    }

    let code_page = u16le(header, 126)?;
    let xenix = version == 5 && name == b"normal.stx" && code_page == 8859;
    let standard_style = name.len() > 4 && name[name.len() - 4..].eq_ignore_ascii_case(b".sty");
    // German Word used .DFV for style sheets. Both observed variants still
    // require the late page directory and both sets of formatting records.
    let german_style = matches!(version, 5 | 7)
        && matches!(code_page, 437 | 850)
        && name.len() > 4
        && name[name.len() - 4..].eq_ignore_ascii_case(b".dfv");
    // The verified Word 3.00 printer name starts where Write stores a page
    // count. Accept this exception only when both formatting maps agree.
    let early_printer = name.is_empty()
        && &header[96..101] == b"PLAIN"
        && header[101..].iter().all(|&b| b == 0)
        && usize::from(u16le(header, 28)?) * 128 == data.len();
    if !early_printer
        && (u16le(header, 96)? != 0
            || !(xenix || standard_style || german_style || (name.is_empty() && version != 0)))
    {
        return Err(AMBIGUOUS);
    }

    let end = u32le(header, 14)? as usize;
    let paragraphs = usize::from(u16le(header, 18)?) * 128;
    let notes = usize::from(u16le(header, 20)?) * 128;
    if end > paragraphs || paragraphs > notes || notes > data.len() {
        return Err(BAD_RANGE);
    }
    if u16le(header, 20)? != u16le(header, 22)? {
        return Err(Error::Unsupported(
            "AcWrd2Tx cannot distinguish active and deleted notes in this Word layout.",
        ));
    }

    let body = data.get(128..end).ok_or(BAD_RANGE)?;
    let unterminated = !body.is_empty() && !body.ends_with(b"\r\n") && !body.ends_with(b"\r\n\x0c");
    // The original style-bearing examples used an explicit final delimiter.
    // For the additional layouts check two independent sequences of offsets.
    if !standard_style || matches!(version, 4 | 7) || unterminated {
        if version != 0 {
            check_directory(header, data.len())?;
        }
        let first = end.div_ceil(128) * 128;
        check_runs(&data[first..paragraphs], end, budget)?;
        check_runs(&data[paragraphs..notes], end + 1, budget)?;
    }
    if xenix {
        require_ascii(body, budget)?;
        let mut text = Text::new(Format::Xenix);
        text.warn("SCO Xenix Word support is experimental. Only ASCII text has been checked. Hidden text may appear.");
        text.legacy(body, 437, budget)?;
        return text.finish(budget);
    }
    let mut text = Text::new(Format::Dos);
    text.warn(
        "Word for DOS support is experimental. Printer symbols, hidden text and note placement may differ.",
    );
    let encoding = match code_page {
        0 => {
            require_ascii(body, budget)?;
            text.warn("No DOS code page is recorded. All text bytes are in the ASCII range.");
            437
        }
        page @ (437 | 737 | 775 | 850 | 852 | 855 | 857 | 860..=866 | 869 | 874) => page,
        _ => return Err(UNKNOWN_ENCODING),
    };
    text.legacy(body, encoding, budget)?;
    text.finish(budget)
}

// The late page directory repeats the start of the area after paragraphs.
// The section, page and summary tables follow in nondecreasing page order.
fn check_directory(header: &[u8], length: usize) -> Result<()> {
    let mut previous = u16le(header, 20)?;
    if u16le(header, 120)? != previous || u16le(header, 122)? != 0 {
        return Err(AMBIGUOUS);
    }
    for offset in [118, 124, 24, 26, 28, 106] {
        let page = u16le(header, offset)?;
        if page < previous || usize::from(page) * 128 > length {
            return Err(AMBIGUOUS);
        }
        previous = page;
    }
    Ok(())
}

// Born, chapter 16, sections 16.3.1 and 16.3.2. Each 128-byte page gives the first
// file position, six bytes per run and the number of runs in the last byte.
fn check_runs(pages: &[u8], expected: usize, budget: &mut Budget<'_>) -> Result<()> {
    let mut position = 128;
    for page in pages.chunks_exact(128) {
        budget.charge(128)?;
        let count = usize::from(page[127]);
        if !(1..=20).contains(&count) || u32le(page, 0)? as usize != position {
            return Err(BAD_FORMATTING);
        }
        for index in 0..count {
            let end = u32le(page, 4 + 6 * index)? as usize;
            if end <= position || end > expected {
                return Err(BAD_FORMATTING);
            }
            position = end;
        }
    }
    if pages.is_empty() || position != expected {
        return Err(BAD_FORMATTING);
    }
    Ok(())
}

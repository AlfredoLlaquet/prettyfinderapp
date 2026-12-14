//! Original test text and independent records. See docs/macintosh.md.
use super::*;

fn read(bytes: &[u8]) -> Result<Document> {
    parse(bytes, &mut Budget::default())
}

fn directory(bytes: &mut Vec<u8>, field: usize, records: &[u8]) {
    let at = bytes.len() as u32;
    bytes[field..field + 4].copy_from_slice(&at.to_be_bytes());
    bytes[field + 4..field + 6].copy_from_slice(&(records.len() as u16).to_be_bytes());
    bytes.extend_from_slice(records);
}

fn word_file(version: u8) -> Vec<u8> {
    let word3 = version == 3;
    let (page, first, last, count, table) = if word3 {
        (128, 120, 14, 124, 30)
    } else {
        (512, 20, 24, 36, 64)
    };
    let mut bytes = vec![0; 512 + page];
    let signature = match version {
        3 => [0xfe, 0x34, 0, 0],
        4 => [0xfe, 0x37, 0, 28],
        _ => [0xfe, 0x37, 0, 35],
    };
    bytes[..4].copy_from_slice(&signature);
    bytes[first..first + 4].copy_from_slice(&256u32.to_be_bytes());
    bytes[last..last + 4].copy_from_slice(&267u32.to_be_bytes());
    bytes[count..count + 4].copy_from_slice(&11u32.to_be_bytes());
    bytes[256..267].copy_from_slice(b"qDq-Gs\xb7\xaeq\t\r");
    // All four runs use the same source text. Only the two middle runs
    // explicitly select Symbol and Zapf Dingbats, respectively.
    for (i, start) in [256u32, 257, 264, 265, 267].iter().enumerate() {
        bytes[512 + i * 4..516 + i * 4].copy_from_slice(&start.to_be_bytes());
    }
    let stride = if word3 { 1 } else { 2 };
    bytes[533] = 50 / stride;
    bytes[534] = 56 / stride;
    bytes[562..567].copy_from_slice(&[4, 0, 0x10, 0, 23]);
    bytes[568..573].copy_from_slice(&[4, 0, 0x10, 0, 13]);
    bytes[512 + page - 1] = 4;
    let mut bins = Vec::new();
    bins.extend_from_slice(&256u32.to_be_bytes());
    bins.extend_from_slice(&267u32.to_be_bytes());
    bins.extend_from_slice(&((512 / page) as u16).to_be_bytes());
    directory(&mut bytes, table + 9 * 6, &bins);
    directory(&mut bytes, table + 12 * 6, &[0, 13, 0, 23]);
    if version == 5 {
        directory(
            &mut bytes,
            194,
            b"\0\x02\0\0\0\x17\x06Symbol\0\0\0\x0d\x0dZapf Dingbats",
        );
    }
    bytes
}

#[test]
fn same_byte_has_different_meanings_in_three_macintosh_fonts() {
    for version in [3, 4, 5] {
        assert_eq!(read(&word_file(version)).unwrap().text, "qΔθ−Γσ•→❑\t\n");
    }
}

fn edit_file() -> Vec<u8> {
    let mut bytes = word_file(5);
    bytes[10] = 0x20;
    bytes[39] = 6;
    // The edits select Symbol for the first letter. The second keeps
    // its original font. The third returns to Times. The final piece
    // selects Symbol within a table and includes the paragraph mark.
    let mut table = vec![
        1, 0, 3, 68, 0, 23, 1, 0, 3, 68, 0, 20, 1, 0, 5, 24, 1, 68, 0, 23, 2, 0, 52,
    ];
    for pos in [0u32, 1, 2, 3, 6] {
        table.extend_from_slice(&pos.to_be_bytes());
    }
    for (at, change) in [(256u32, 0x8000u16), (258, 0), (257, 0x8001), (264, 0x8002)] {
        table.extend_from_slice(&[0, 0]);
        table.extend_from_slice(&at.to_be_bytes());
        table.extend_from_slice(&change.to_be_bytes());
    }
    directory(&mut bytes, 172, &table);
    bytes
}

#[test]
fn edits_select_and_cancel_symbol_in_the_current_text_only() {
    let data = edit_file();
    assert_eq!(read(&data).unwrap().text, "θθDθ\t\n");
}

#[test]
fn ambiguous_fonts_and_invalid_formatting_never_select_a_font_by_accident() {
    let mut bytes = word_file(5);
    let at = u32be(&bytes, 194).unwrap() as usize;
    bytes[at + 7] = b'X';
    assert_eq!(read(&bytes).unwrap().text, "qDq-Gs∑Æ❑\t\n");
    for index in [533, 1023, 1024, 1033] {
        let mut bytes = word_file(5);
        bytes[index] = if index == 533 { 1 } else { 255 };
        let result = read(&bytes).unwrap();
        assert_eq!(result.text, "qDq-Gs∑Æq\t\n");
        assert!(result.warnings.iter().any(|w| w.contains("font")));
    }
}

#[test]
fn macintosh_glyphs_obey_limits_and_survive_a_missing_character_mapping() {
    let mut bytes = word_file(5);
    bytes[257] = 0x80;
    let result = read(&bytes).unwrap();
    assert_eq!(result.text, "q�θ−Γσ•→❑\t\n");
    assert!(result.warnings.iter().any(|w| w.contains("replacement")));
    for mode in 0..3 {
        let mut budget = Budget::default();
        match mode {
            0 => budget.remaining.output_bytes = 12,
            1 => budget.remaining.work = 400,
            _ => budget.remaining.allocation_bytes = 10,
        }
        assert!(matches!(parse(&bytes, &mut budget), Err(Error::Limit(_))));
    }
    for end in 0..bytes.len() {
        let _ = read(&bytes[..end]);
    }
}

#[test]
fn final_word_four_font_boundary_cannot_extend_the_document() {
    let mut bytes = word_file(4);
    // In nine ordinary saves the last directory entry extends one byte
    // beyond the final formatting boundary. The text itself ends at 267.
    bytes[1031] += 1;
    bytes[267] = b'Z';
    assert_eq!(read(&bytes).unwrap().text, "qΔθ−Γσ•→❑\t\n");
    // Some have one additional empty run at that same final position.
    bytes[1023] = 5;
    bytes.copy_within(532..536, 536);
    bytes[532..536].copy_from_slice(&267u32.to_be_bytes());
    assert_eq!(read(&bytes).unwrap().text, "qΔθ−Γσ•→❑\t\n");
    bytes[1031] += 1;
    assert_eq!(read(&bytes).unwrap().text, "qDq-Gs∑Æq\t\n");
}

fn extended_header() -> Vec<u8> {
    let mut bytes = vec![0; 2560];
    bytes[..4].copy_from_slice(&[0xfe, 0x37, 0, 35]);
    bytes[13] = 25;
    bytes[20..24].copy_from_slice(&512u32.to_be_bytes());
    bytes[24..28].copy_from_slice(&519u32.to_be_bytes());
    bytes[39] = 4;
    bytes[43] = 2;
    bytes[185] = 2;
    bytes[187] = 1;
    bytes[512..519].copy_from_slice(b"qGq\rx\r\r");
    for (page, from, to) in [(2, 512u32, 514u32), (3, 514, 519), (4, 512, 519)] {
        let at = page * 512;
        bytes[at..at + 4].copy_from_slice(&from.to_be_bytes());
        bytes[at + 4..at + 8].copy_from_slice(&to.to_be_bytes());
        bytes[at + 511] = 1;
    }
    bytes[1032] = 30;
    bytes[1084..1089].copy_from_slice(&[4, 0, 0x10, 0, 1]);
    for (field, first) in [(118, 2u8), (124, 4)] {
        directory(&mut bytes, field, &[0, 0, 2, 0, 0, 0, 2, 7, 0, first]);
    }
    directory(&mut bytes, 194, b"\0\x01\0\0\0\x01\x06Symbol");
    bytes
}

#[test]
fn two_independent_page_sequences_confirm_the_later_text_start() {
    let bytes = extended_header();
    assert_eq!(read(&bytes).unwrap().text, "θΓq\nx\n");
    for at in [
        3, 10, 13, 23, 27, 39, 43, 123, 129, 185, 187, 256, 511, 515, 518, 1027, 1031, 1539, 1543,
        2051, 2055, 2559, 2567, 2569, 2577, 2579,
    ] {
        let mut damaged = bytes.clone();
        damaged[at] ^= 0x20;
        assert!(read(&damaged).is_err(), "Changed byte {at}");
    }
    for end in 0..2580 {
        assert!(read(&bytes[..end]).is_err());
    }
}

#[test]
fn conflicting_names_do_not_change_a_roman_letter_into_a_symbol() {
    let mut bytes = extended_header();
    directory(
        &mut bytes,
        194,
        b"\0\x02\0\0\0\x01\x05Times\0\0\0\x01\x06Symbol",
    );
    let result = read(&bytes).unwrap();
    assert_eq!(result.text, "qGq\nx\n");
    assert!(result.warnings.iter().any(|w| w.contains("font records")));
}

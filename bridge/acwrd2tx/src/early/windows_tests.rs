//! Documents assembled by hand. No third-party data or text.
use crate::{extract, extract_with, Error, Format, Limits};

fn number(data: &mut [u8], at: usize, value: usize) {
    data[at..at + 4].copy_from_slice(&(value as u32).to_le_bytes());
}

fn document(body: &[u8]) -> Vec<u8> {
    let mut data = vec![0; 384];
    data[..4].copy_from_slice(&[0x9b, 0xa5, 33, 0]);
    data[6] = 2;
    data.extend_from_slice(body);
    number(&mut data, 24, 384);
    number(&mut data, 28, 384 + body.len());
    number(&mut data, 32, 384 + body.len());
    number(&mut data, 52, body.len());
    data
}

// The old beginning must disappear. Read the new beginning at the end of
// the manuscript, then return to the original closing sentence.
fn fast_save(secondary: bool) -> Vec<u8> {
    edited_opening(secondary, b"\x13code\x14Hello\x15 ")
}

fn edited_opening(secondary: bool, opening: &[u8]) -> Vec<u8> {
    let mut data = document(b"Deleted. Done.\r\n");
    data[10] = 0x24;
    let mut pieces = vec![(data.len(), opening.len()), (393, 7)];
    data.extend_from_slice(opening);
    number(&mut data, 52, opening.len() + 7);
    if secondary {
        let added = b"Note.\r\nHead.\r\n\xff\0\r\nComment.\r\n\r\n";
        pieces.push((data.len(), added.len()));
        data.extend_from_slice(added);
        for (index, size) in [7, 7, 4, 10].into_iter().enumerate() {
            number(&mut data, 56 + 4 * index, size);
        }
    }
    let table = data.len();
    let size = 4 + 12 * pieces.len();
    number(&mut data, 0x112, table);
    data[0x116] = (5 + 3 + size) as u8;
    data.extend_from_slice(&[1, 2, 0, 0, 0, 2, size as u8, 0]);
    let mut position = 0u32;
    data.extend_from_slice(&position.to_le_bytes());
    for (_, length) in &pieces {
        position += *length as u32;
        data.extend_from_slice(&position.to_le_bytes());
    }
    for (offset, _) in pieces {
        data.extend_from_slice(&[0, 2]);
        data.extend_from_slice(&(offset as u32).to_le_bytes());
        data.extend_from_slice(&[0, 0]);
    }
    let end = data.len();
    number(&mut data, 32, end);
    data.extend_from_slice(b"Outside the declared file.\r\n");
    data
}

#[test]
fn active_pieces_replace_old_text_and_keep_only_printable_stories() {
    for (secondary, expected) in [
        (false, "Hello Done.\n"),
        (true, "Hello Done.\nNote.\nHead.\n"),
    ] {
        let data = fast_save(secondary);
        let document = extract(&data).unwrap();
        assert_eq!(document.format, Format::Windows);
        assert_eq!(document.text, expected);
        assert!(!document.warnings.is_empty());
    }
}

#[test]
fn damaged_edit_records_never_expose_an_older_draft() {
    let data = fast_save(false);
    let at = data.len() - b"Outside the declared file.\r\n".len() - 36;
    for end in 0..at + 36 {
        assert!(extract(&data[..end]).is_err());
    }
    for (offset, value) in [
        (10, 0),
        (0x116, 0),
        (0x116, 35),
        (at, 3),
        (at + 1, 99),
        (at + 5, 1),
        (at + 6, 27),
        (at + 8, 1),
        (at + 12, 0),
        (at + 16, 200),
        (at + 22, 0),
        (at + 31, 255),
        (52, 16),
    ] {
        let mut damaged = data.clone();
        damaged[offset] = value;
        assert!(extract(&damaged).is_err(), "offset {offset}");
    }
    for (offset, value) in [
        (0x112, 399),
        (at + 22, at - 1),
        (at + 30, 383),
        (32, at + 35),
    ] {
        let mut damaged = data.clone();
        number(&mut damaged, offset, value);
        assert!(extract(&damaged).is_err());
    }
    let mut protected = data;
    protected[11] = 1;
    assert_eq!(extract(&protected), Err(Error::Encrypted));
}

#[test]
fn limits_and_cancellation_stop_a_fast_save_without_partial_text() {
    let data = fast_save(true);
    for limits in [
        Limits {
            allocation_bytes: 10,
            ..Limits::default()
        },
        Limits {
            work: 400,
            ..Limits::default()
        },
        Limits {
            output_bytes: 5,
            ..Limits::default()
        },
    ] {
        assert!(matches!(
            extract_with(&data, limits, &|| false),
            Err(Error::Limit(_))
        ));
    }
    assert_eq!(
        extract_with(&data, Limits::default(), &|| true),
        Err(Error::Cancelled)
    );
}

#[test]
fn an_english_word_one_sample_code_does_not_identify_a_cyrillic_encoding() {
    let data = document(b"\xe9\r\n");
    assert!(matches!(extract(&data), Err(Error::Unsupported(_))));
}

#[test]
fn a_template_can_have_a_separate_glossary_that_is_not_manuscript_text() {
    let mut data = document(b"Letter.\r\n");
    data[10] = 1;
    data[8] = 1;
    data.resize(512, 0);
    let mut glossary = document(b"Glossary only.\r\n");
    glossary[10] = 2;
    let end = 512 + glossary.len();
    number(&mut glossary, 24, 512 + 384);
    number(&mut glossary, 28, end);
    number(&mut glossary, 32, end);
    number(&mut data, 32, end);
    data.extend_from_slice(&glossary);
    let result = extract(&data).unwrap();
    assert_eq!(result.text, "Letter.\n");
    assert!(result
        .warnings
        .iter()
        .any(|message| message.contains("glossary")));
    for (offset, value) in [(10, 0), (8, 2), (512, 0xdb), (522, 0), (520, 1), (536, 0)] {
        let mut damaged = data.clone();
        damaged[offset] = value;
        assert!(extract(&damaged).is_err(), "offset {offset}");
    }
}

#[test]
fn the_os2_header_and_body_agree_before_we_read_text() {
    let mut data = document(b"Red\xa0ink.\r\nBlack ink.\r\n");
    data[0] = 0x9c;
    data[4..6].copy_from_slice(&0x2040u16.to_le_bytes());
    data[10] = 1;
    data[12] = 25;
    let result = extract(&data).unwrap();
    assert_eq!(result.format, Format::Os2);
    assert_eq!(result.text, "Red\u{a0}ink.\nBlack ink.\n");
    assert!(result
        .warnings
        .iter()
        .any(|message| message.contains("OS/2")));
    for (offset, value) in [
        (2, 45),
        (4, 1),
        (6, 3),
        (10, 4),
        (12, 0),
        (24, 0),
        (52, 255),
        (387, 0x82),
    ] {
        let mut damaged = data.clone();
        damaged[offset] = value;
        assert!(extract(&damaged).is_err(), "offset {offset}");
    }
}

// An empty second cell and the end of the row each occupy two bytes.
// Only the paragraph formatting distinguishes the two.
fn table(edited: bool) -> Vec<u8> {
    let mut data = document(b"Red\r\x07\r\x07\r\x07Next.\r\n");
    let mut begin = 384;
    if edited {
        data[10] = 0x14;
        data.extend_from_within(384..);
        begin = 400;
        data[384..393].fill(b'X');
        number(&mut data, 0x112, 432);
        data[0x116] = 19;
        data.resize(432, 0);
        data.extend_from_slice(&[2, 16, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 2, 0x90, 1, 0, 0, 0, 0]);
    }
    data.resize(1024, 0);
    number(&mut data, 32, 1024);
    number(&mut data, 166, 480);
    data[170] = 10;
    number(&mut data, 480, begin);
    number(&mut data, 484, begin + 16);
    data[488] = 1;
    let page = &mut data[512..];
    page[511] = 4;
    for (index, delta) in [0, 5, 7, 9, 16].into_iter().enumerate() {
        number(page, 4 * index, begin + delta);
    }
    page[20..24].copy_from_slice(&[100, 100, 120, 0]);
    page[200] = 5;
    page[208..210].copy_from_slice(&[24, 1]);
    page[240] = 6;
    page[248..252].copy_from_slice(&[24, 1, 25, 1]);
    data
}

#[test]
fn the_row_mark_has_its_own_paragraph_properties_even_after_an_edit() {
    for edited in [false, true] {
        let data = table(edited);
        assert_eq!(extract(&data).unwrap().text, "Red\t\t\nNext.\n");
    }
}

#[test]
fn an_unreadable_row_record_does_not_destroy_any_words() {
    for (offset, value) in [
        (170, 8),
        (488, 2),
        (1023, 255),
        (534, 255),
        (752, 255),
        (760, 255),
    ] {
        let mut data = table(false);
        data[offset] = value;
        let document = extract(&data).unwrap();
        assert_eq!(document.text, "Red\t\t\tNext.\n");
        assert!(document
            .warnings
            .iter()
            .any(|message| message.contains("row")));
    }
}

#[test]
fn a_word_two_index_can_point_to_a_sequence_of_consecutive_pages() {
    let mut data = table(false);
    data[..4].copy_from_slice(&[0xdb, 0xa5, 45, 0]);
    data[0x140] = 1;
    data[0x144] = 2;
    data.extend_from_within(512..);
    number(&mut data, 32, 1536);
    let first = &mut data[512..1024];
    first[511] = 2;
    first[12..14].copy_from_slice(&[100, 100]);
    let second = &mut data[1024..];
    second[511] = 2;
    second.copy_within(8..20, 0);
    second[12..14].copy_from_slice(&[120, 0]);
    assert_eq!(extract(&data).unwrap().text, "Red\t\t\nNext.\n");
}

#[test]
fn word_two_locates_edits_after_the_additional_printer_records() {
    let mut data = fast_save(true);
    data[..8].copy_from_slice(&[0xdb, 0xa5, 45, 0, 0x2f, 0x40, 9, 4]);
    data.copy_within(0x112..0x118, 0x11e);
    data[0x112..0x118].fill(0);
    data[0x116] = 52; // Size of the document properties in this layout.
    data[406..411].copy_from_slice(b"A\xe7a\xed!"); // The active field result.
    let result = extract(&data).unwrap();
    assert_eq!(result.text, "Açaí! Done.\nNote.\nHead.\n");
    data[0x122] = 2;
    assert!(matches!(extract(&data), Err(Error::Malformed(_))));
}

#[test]
fn word_two_templates_share_the_separate_glossary_layout() {
    let mut data = document(b"Letter.\r\n");
    data[..8].copy_from_slice(&[0xdb, 0xa5, 45, 0, 0x31, 0x40, 9, 4]);
    data[10] = 1;
    data[8] = 1;
    data.resize(512, 0);
    data.extend_from_within(..384);
    data.extend_from_slice(b"Glossary.\r\n");
    data[512 + 8] = 0;
    data[512 + 10] = 2;
    data[512 + 0x116] = 52;
    let end = data.len();
    number(&mut data, 32, end);
    number(&mut data, 512 + 24, 512 + 384);
    number(&mut data, 512 + 28, end);
    number(&mut data, 512 + 32, end);
    number(&mut data, 512 + 52, 11);
    assert_eq!(extract(&data).unwrap().text, "Letter.\n");
    data[512 + 0x122] = 1;
    assert!(extract(&data).is_err());
}

#[test]
fn cancellation_during_piece_assembly_stops_before_decoding() {
    let data = edited_opening(false, &vec![b'X'; 8192]);
    let calls = std::cell::Cell::new(0);
    let cancel = || {
        calls.set(calls.get() + 1);
        calls.get() == 2
    };
    assert_eq!(
        extract_with(&data, Limits::default(), &cancel),
        Err(Error::Cancelled)
    );
}

#[test]
fn optional_table_formatting_still_respects_work_and_memory_limits() {
    let data = table(false);
    for limits in [
        Limits {
            work: 800,
            ..Limits::default()
        },
        Limits {
            allocation_bytes: 8,
            ..Limits::default()
        },
    ] {
        assert!(matches!(
            extract_with(&data, limits, &|| false),
            Err(Error::Limit(_))
        ));
    }
}

#[test]
fn tables_preserve_the_following_story_but_never_a_macro() {
    let mut data = table(true);
    // A proposed split inside the table would leave the body without
    // its paragraph mark. Reject that split even when all counts add up.
    number(&mut data, 52, 9);
    number(&mut data, 60, 14);
    number(&mut data, 64, 7);
    number(&mut data, 439, 32);
    data[416..432].copy_from_slice(b"Head.\r\nMacro\r\n\r\n");
    assert!(matches!(extract(&data), Err(Error::Malformed(_))));
    number(&mut data, 52, 16);
    number(&mut data, 60, 7);
    assert_eq!(extract(&data).unwrap().text, "Red\t\t\nNext.\nHead.\n");
}

#[test]
fn word_one_reserves_byte_160_for_a_nonbreaking_space() {
    // Microsoft Knowledge Base article Q81148 covers 1.x and 2.x.
    let data = document(b"Page\xa03\r\n");
    assert_eq!(extract(&data).unwrap().text, "Page\u{a0}3\n");
}

// An annotated glossary has its own body, annotation section and closing
// paragraph mark. Its entry list gives a second check on both boundaries.
fn annotated_glossary(os2: bool) -> Vec<u8> {
    let mut data = document(b"Sign \x13instruction\x15here.\r\n");
    if os2 {
        data[0] = 0x9c;
        data[4..6].copy_from_slice(&0x2040u16.to_le_bytes());
        data[12] = 25;
    }
    data[8] = 1;
    data[10] = 1;
    data.resize(512, 0);
    data.extend_from_within(..384);
    data[520] = 0;
    data[522] = 2;
    let start = data.len();
    let body = b"Private glossary.\r\n";
    let annotation = if os2 {
        b"\r\n".as_slice()
    } else {
        b"Private note.\r\n"
    };
    data.extend_from_slice(body);
    data.extend_from_slice(annotation);
    data.extend_from_slice(b"\r\n");
    let end = data.len();
    number(&mut data, 512 + 24, start);
    number(&mut data, 512 + 28, end);
    number(&mut data, 512 + 52, body.len());
    number(&mut data, 512 + 68, annotation.len());
    number(&mut data, 512 + 148, end);
    data[512 + 152] = 12;
    data.resize(end + 12, 0);
    number(&mut data, end + 4, body.len() - 2);
    number(&mut data, end + 8, end - start);
    number(&mut data, 32, end + 12);
    number(&mut data, 512 + 32, end + 12);
    data
}

#[test]
fn the_glossary_and_its_annotation_stay_out_of_both_templates() {
    for os2 in [false, true] {
        let data = annotated_glossary(os2);
        let document = extract(&data).unwrap();
        assert_eq!(document.text, "Sign here.\n");
        assert!(document
            .warnings
            .iter()
            .any(|message| message.contains("glossary")));
        let index = data.len() - 12;
        for offset in [
            520,
            522,
            512 + 56,
            512 + 60,
            512 + 64,
            512 + 68,
            512 + 152,
            896 + b"Private glossary.\r\n".len() - 1,
            index - 3,
            index - 1,
            index,
            index + 4,
            index + 8,
        ] {
            let mut damaged = data.clone();
            damaged[offset] ^= 1;
            assert!(extract(&damaged).is_err(), "offset {offset}");
        }
    }
}

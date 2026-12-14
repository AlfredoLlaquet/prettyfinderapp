use super::*;

fn set32(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn set16(bytes: &mut [u8], offset: usize, value: u16) {
    bytes[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn document(text: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0; 2048];
    set16(&mut bytes, 0, 0xa5dc);
    set16(&mut bytes, 2, 101);
    set16(&mut bytes, 6, 0x0409);
    set32(&mut bytes, 24, 768);
    set32(&mut bytes, 28, 768 + text.len() as u32);
    set32(&mut bytes, 32, 2048);
    set32(&mut bytes, 52, text.len() as u32);
    bytes[768..768 + text.len()].copy_from_slice(text);
    bytes
}

fn read(bytes: &[u8]) -> Result<Document> {
    extract_stream(bytes, &mut Budget::default())
}

#[test]
fn keeps_fields_and_stories_in_logical_order_without_code_or_comments() {
    let mut word = document(b"A\x13PAGE\x141\x15\x07B\rF\rH\rM\rC\rE\rT\rX\r\r");
    for (index, count) in [12, 2, 2, 2, 2, 2, 2, 2].into_iter().enumerate() {
        set32(&mut word, 52 + 4 * index, count);
    }
    let doc = read(&word).unwrap();
    assert_eq!(doc.format, Format::Word6);
    assert!(doc.warnings.is_empty());
    assert_eq!(doc.text, "A1\tB\nF\nH\nE\nT\nX\n");
    word[768 + 26] = b'!';
    assert_eq!(read(&word), Err(BAD_LENGTH));
}

fn fast_save() -> Vec<u8> {
    let mut word = document(b"now\rdiscard");
    set16(&mut word, 2, 104);
    set16(&mut word, 10, 4);
    set32(&mut word, 52, 9);
    word[901..906].copy_from_slice(b"Keep ");
    set32(&mut word, 352, 1550);
    set32(&mut word, 356, 37);
    // A property record contains a false table marker. The real table
    // places new text after fcMac logically before the retained fragment.
    word[1550..1555].copy_from_slice(&[1, 1, 0, 2, 2]);
    set32(&mut word, 1555, 28);
    set32(&mut word, 1563, 5);
    set32(&mut word, 1567, 9);
    set32(&mut word, 1573, 901);
    set16(&mut word, 1577, 1);
    set32(&mut word, 1581, 768);
    word
}

#[test]
fn fast_saves_recover_current_pieces_only() {
    let word = fast_save();
    assert_eq!(read(&word).unwrap().text, "Keep now\n");
    for (offset, bad_value) in [
        (356, 0),
        (1555, 27),
        (1559, 1),
        (1563, 9),
        (1567, 8),
        (1573, 0),
        (1573, 1549),
        (1581, u32::MAX),
    ] {
        let mut damaged = word.clone();
        set32(&mut damaged, offset, bad_value);
        assert!(matches!(read(&damaged), Err(Error::Malformed(_))));
    }
    let mut damaged = word;
    set16(&mut damaged, 1577, 3);
    assert_eq!(read(&damaged), Err(BAD_PIECES));
    set16(&mut damaged, 10, 0);
    assert_eq!(read(&damaged), Err(BAD_PIECES));
}

fn add_font(word: &mut [u8], charset: u8) {
    set32(word, 208, 700);
    set32(word, 212, 10);
    word[700..710].copy_from_slice(&[10, 0, 7, 0, 0, 0, charset, 0, b'F', 0]);
}

#[test]
fn a_direct_cyrillic_font_overrides_english_for_its_run_only() {
    let mut word = document(b"\xc0\xc0\r");
    add_font(&mut word, 204);
    set32(&mut word, 184, 710);
    set32(&mut word, 188, 10);
    set32(&mut word, 710, 768);
    set32(&mut word, 714, 771);
    set16(&mut word, 718, 2);

    let page = &mut word[1024..1536];
    set32(page, 0, 768);
    set32(page, 4, 769);
    set32(page, 8, 771);
    page[12] = 250;
    page[500..506].copy_from_slice(&[5, 85, 1, 93, 0, 0]);
    page[511] = 2;

    assert_eq!(read(&word).unwrap().text, "АÀ\n");
    assert_eq!(direct_properties(&[98, 93, 99, 0, 0]).unwrap().font, None);
    assert!(direct_properties(&[93, 0]).is_err());
    word[1024 + 12] = 255;
    word[1024 + 510] = 7;
    assert!(matches!(read(&word), Err(Error::Malformed(_))));
}

#[test]
fn language_and_macintosh_metadata_change_the_mapping() {
    let mut word = document(b"\xe9\r");
    set16(&mut word, 6, 0x0403);
    assert_eq!(read(&word).unwrap().text, "é\n");
    set16(&mut word, 6, 0x0419);
    assert_eq!(read(&word).unwrap().text, "й\n");
    set16(&mut word, 6, 0);
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    set16(&mut word, 6, 0x0409);
    word[18] = 1;
    set16(&mut word, 20, 256);
    word[768] = 0x8e;
    assert_eq!(read(&word).unwrap().text, "é\n");
}

#[test]
fn japanese_units_are_encoded_character_codes_not_unicode() {
    let mut word = document(&[0xa0, 0x82, 0x41, 0, 0xa5, 0x20, 13, 0]);
    set16(&mut word, 0, 0xa697);
    set16(&mut word, 10, 0x1000);
    set32(&mut word, 52, 4);
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    add_font(&mut word, 128);
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "あA�\n");
    assert!(doc
        .warnings
        .iter()
        .any(|message| message.contains("U+FFFD")));
    word[706] = 134;
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
}

#[test]
fn single_byte_language_examples_preserve_original_characters() {
    // The byte values come from separate Python codec lookups.
    for (language, byte, expected) in [
        (0x0415, 0xa3, "Ł"),
        (0x0419, 0xc6, "Ж"),
        (0x0403, 0xe7, "ç"),
        (0x0408, 0xd9, "Ω"),
        (0x041f, 0xf0, "ğ"),
        (0x040d, 0xe0, "א"),
        (0x0401, 0xda, "ع"),
        (0x0427, 0xeb, "ė"),
        (0x042a, 0xf5, "ơ"),
        (0x041e, 0xa1, "ก"),
    ] {
        let mut word = document(&[byte, 13]);
        set16(&mut word, 6, language);
        let doc = read(&word).unwrap();
        assert_eq!(doc.text, format!("{expected}\n"));
        assert!(!doc.warnings.is_empty());
    }
}

#[test]
fn japanese_fast_saves_count_two_bytes_per_position_on_macintosh() {
    let mut word = fast_save();
    set16(&mut word, 0, 0xa697);
    set16(&mut word, 10, 0x1004);
    set32(&mut word, 28, 778);
    word[18] = 1;
    set16(&mut word, 20, 256);
    add_font(&mut word, 128);
    set32(&mut word, 52, 4);
    set32(&mut word, 1563, 2);
    set32(&mut word, 1567, 4);
    set32(&mut word, 1573, 902);
    word[902..906].copy_from_slice(&[0xa0, 0x82, 0xa2, 0x82]);
    word[768..772].copy_from_slice(&[0xa4, 0x82, 13, 0]);
    assert_eq!(read(&word).unwrap().text, "あいう\n");
}

#[test]
fn encrypted_incomplete_or_unrecognized_documents_never_return_partial_text() {
    let mut word = document(b"Read me\r");
    for end in [0, 2, 6, 12, 32, 63, 768, 2047] {
        assert!(read(&word[..end]).is_err());
    }
    set32(&mut word, 52, u32::MAX);
    assert_eq!(read(&word), Err(BAD_LENGTH));
    set16(&mut word, 2, 103);
    assert!(matches!(read(&word), Err(Error::Unsupported(_))));
    set16(&mut word, 10, 0x0100);
    assert_eq!(read(&word[..12]), Err(Error::Encrypted));
}

fn chinese_document() -> Vec<u8> {
    // Microsoft's code page 950 includes a box corner at F9E6.
    let mut word = document(&[0xa4, 0xa4, 0xe5, 0xa4, 0xe6, 0xf9, b'A', 0, 13, 0]);
    set16(&mut word, 0, 0xa699);
    set16(&mut word, 10, 0x1000);
    set32(&mut word, 52, 5);
    add_font(&mut word, 136);
    word
}

#[test]
fn traditional_chinese_uses_windows_950_only_for_the_verified_layout() {
    let mut word = chinese_document();
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "中文╒A\n");
    assert_eq!(doc.warnings.len(), 1);
    word[768..770].copy_from_slice(&0xc6a1u16.to_le_bytes());
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "�文╒A\n");
    assert_eq!(doc.warnings.len(), 2);

    for (offset, alternative) in [(0, 0xa698), (2, 104), (10, 0), (10, 0x1004), (18, 1)] {
        let mut changed = word.clone();
        set16(&mut changed, offset, alternative);
        assert!(matches!(read(&changed), Err(Error::Unsupported(_))));
    }
    for font in [0, 128, 129, 134] {
        word[706] = font;
        assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    }
    word[706] = 136;
    set32(&mut word, 28, 777);
    assert_eq!(read(&word), Err(BAD_LENGTH));
}

#[test]
fn chinese_output_stays_within_the_callers_limits() {
    let mut budget = Budget::default();
    budget.remaining.output_bytes = 10;
    assert!(matches!(
        extract_stream(&chinese_document(), &mut budget),
        Err(Error::Limit(_))
    ));
    budget = Budget::default();
    budget.remaining.work = 1;
    assert!(matches!(
        extract_stream(&chinese_document(), &mut budget),
        Err(Error::Limit(_))
    ));
    budget = Budget::default();
    budget.cancelled = &|| true;
    assert_eq!(
        extract_stream(&chinese_document(), &mut budget),
        Err(Error::Cancelled)
    );
}

fn mixed_document() -> Vec<u8> {
    let mut word = document(b"\x92\xd5\x92\r");
    set16(&mut word, 2, 104);
    add_font(&mut word, 77);
    word[18] = 1;
    set16(&mut word, 22, 256);

    // Only the second byte carries the Macintosh character set override.
    set32(&mut word, 184, 710);
    set32(&mut word, 188, 10);
    set32(&mut word, 710, 768);
    set32(&mut word, 714, 772);
    set16(&mut word, 718, 2);
    let page = &mut word[1024..1536];
    for index in 0..4 {
        set32(page, index * 4, [768, 769, 770, 772][index]);
    }
    page[17] = 250;
    page[500..508].copy_from_slice(&[7, 99, 24, 0, 73, 1, 0, 1]);
    page[511] = 3;
    word
}

#[test]
fn pasted_text_can_switch_between_windows_and_macintosh_in_either_direction() {
    let mut word = mixed_document();
    assert_eq!(read(&word).unwrap().text, "’’’\n");
    word[18] = 0;
    set16(&mut word, 22, 0);
    word[706] = 0;
    assert_eq!(read(&word).unwrap().text, "’’’\n");
    word[18] = 1;
    set16(&mut word, 20, 256);
    set16(&mut word, 22, 256);
    word[706] = 77;
    word[768..771].copy_from_slice(&[0xd5, 0x92, 0xd5]);
    word[1024 + 507] = 0;
    assert_eq!(read(&word).unwrap().text, "’’’\n");
}

#[test]
fn mixed_saves_need_consistent_character_sets_and_complete_properties() {
    let mut word = mixed_document();
    set16(&mut word, 22, 0);
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    set16(&mut word, 22, 256);
    set16(&mut word, 6, 0x0419);
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    set16(&mut word, 6, 0x0409);
    word[1024 + 507] = 3;
    assert_eq!(read(&word), Err(UNKNOWN_ENCODING));
    word[1024 + 500] = 6;
    assert!(matches!(read(&word), Err(Error::Malformed(_))));
}

#[test]
fn double_terminator_needs_matching_note_and_header_indexes() {
    let mut word = document(b"A\rF\r\rH\r\r\r\r");
    set32(&mut word, 52, 2);
    set32(&mut word, 56, 3);
    set32(&mut word, 60, 3);
    assert_eq!(read(&word), Err(BAD_LENGTH));
    for (entry, offset, limit, last) in [(3, 700, 1, 7), (11, 712, 2, 5)] {
        set32(&mut word, 88 + 8 * entry, offset as u32);
        set32(&mut word, 92 + 8 * entry, 12);
        set32(&mut word, offset + 4, limit);
        set32(&mut word, offset + 8, last);
    }
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "A\nF\n\nH\n\n");
    assert!(!doc.warnings.is_empty());
    for index in [700, 704, 708, 712, 716, 720, 776, 777] {
        let mut damaged = word.clone();
        damaged[index] = b'x';
        assert_eq!(read(&damaged), Err(BAD_LENGTH));
    }
    set16(&mut word, 2, 104);
    assert_eq!(read(&word), Err(BAD_LENGTH));
}

#[test]
fn every_chinese_code_matches_the_vendor_checksum_including_gaps() {
    // The expected checksum covers all 65,536 positions in Microsoft's
    // CP950 reference, using 0xffff wherever the reference has no assignment.
    let checksum = (0..=u16::MAX).fold(0xcbf29ce484222325u64, |state, unit| {
        let value = cp950(unit).map_or(0xffff, u32::from);
        (state ^ u64::from(value)).wrapping_mul(0x100000001b3)
    });
    assert_eq!(checksum, 0xde8f9d408773c741);
}

#[test]
fn spacing_before_a_font_change_preserves_a_czech_letter() {
    // The sample uses the same byte twice. Only the first position has
    // a Central European font. The spacing operand contains a false opcode.
    let mut word = document(b"\xf8\xf8\r");
    add_font(&mut word, 238);
    set32(&mut word, 184, 710);
    set32(&mut word, 188, 10);
    set32(&mut word, 710, 768);
    set32(&mut word, 714, 771);
    set16(&mut word, 718, 2);
    let page = &mut word[1024..1536];
    set32(page, 0, 768);
    set32(page, 4, 769);
    set32(page, 8, 771);
    page[12] = 250;
    page[500..510].copy_from_slice(&[9, 96, 93, 0, 97, 5, 4, 93, 0, 0]);
    page[511] = 2;
    assert_eq!(read(&word).unwrap().text, "řø\n");
    word[1024 + 500] = 2;
    assert!(matches!(read(&word), Err(Error::Malformed(_))));
}

fn table_document() -> Vec<u8> {
    let mut word = document(b"A\x07\x07\x07B\x07\x07\x07");
    set32(&mut word, 192, 700);
    set32(&mut word, 196, 10);
    set32(&mut word, 700, 768);
    set32(&mut word, 704, 776);
    set16(&mut word, 708, 2);
    let page = &mut word[1024..1536];
    for (index, offset) in [768, 770, 771, 772, 774, 775, 776].into_iter().enumerate() {
        set32(page, index * 4, offset);
    }
    // A row flag inside another property's operand is not a row.
    page[28 + 7] = 240;
    page[480..489].copy_from_slice(&[4, 0, 0, 20, 24, 1, 25, 1, 0]);
    for index in [2, 5] {
        page[28 + 7 * index] = 250;
    }
    page[500..507].copy_from_slice(&[3, 0, 0, 24, 1, 25, 1]);
    page[511] = 6;
    word
}

#[test]
fn the_end_of_a_row_differs_from_an_empty_cell() {
    let mut word = table_document();
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "A\t\t\nB\t\t\n");
    assert!(doc.warnings.is_empty());
    // Move the second row in front of the first by changing the active pieces.
    set16(&mut word, 2, 104);
    set16(&mut word, 10, 4);
    set32(&mut word, 352, 1550);
    set32(&mut word, 356, 38);
    word[1550..1556].copy_from_slice(&[1, 2, 0, 153, 14, 2]);
    set32(&mut word, 1556, 28);
    set32(&mut word, 1564, 4);
    set32(&mut word, 1568, 8);
    set32(&mut word, 1574, 772);
    set16(&mut word, 1578, 1);
    set32(&mut word, 1582, 768);
    assert_eq!(read(&word).unwrap().text, "B\t\t\nA\t\t\n");

    // An unsupported edit to the first piece must not affect the second.
    word[1553] = 25;
    word[1554] = 0;
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "B\t\t\tA\t\t\n");
}

#[test]
fn invalid_table_properties_preserve_cells_and_report_uncertainty() {
    let word = table_document();
    for index in [196, 708, 1024 + 500, 1535] {
        let mut damaged = word.clone();
        damaged[index] = 255;
        let doc = read(&damaged).unwrap();
        assert_eq!(doc.text, "A\t\t\tB\t\t\t");
        assert!(!doc.warnings.is_empty());
    }
    let mut budget = Budget::default();
    budget.remaining.work = 14;
    assert!(matches!(
        extract_stream(&word, &mut budget),
        Err(Error::Limit(_))
    ));
}

#[test]
fn a_page_boundary_cannot_shorten_a_paragraph_into_a_row_marker() {
    let mut word = table_document();
    set32(&mut word, 1024 + 24, 777);
    let doc = read(&word).unwrap();
    assert_eq!(doc.text, "A\t\t\nB\t\t\t");
    assert!(!doc.warnings.is_empty());
}

#[test]
fn bounded_changes_to_the_new_layouts_preserve_the_output_limit() {
    for mut bytes in [
        chinese_document(),
        mixed_document(),
        table_document(),
        fast_save(),
    ] {
        for index in 0..bytes.len() {
            bytes[index] ^= 0xff;
            let mut budget = Budget::default();
            budget.remaining.output_bytes = 24;
            budget.remaining.work = 8192;
            if let Ok(doc) = extract_stream(&bytes, &mut budget) {
                assert!(doc.text.len() <= 24);
            }
            bytes[index] ^= 0xff;
        }
    }
}

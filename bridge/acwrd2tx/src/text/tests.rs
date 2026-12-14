use super::*;

#[test]
fn markers_keep_paragraphs_tabs_empty_cells_and_both_hyphens() -> Result<()> {
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    text.compressed(
        b"\x01A\x02\x03\x04\x05\x08\x07\x07B\tC\x1eD\x1fE\r\r\x0b\x0c\x0e",
        &mut budget,
    )?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "A\t\tB\tC\u{2011}D\u{ad}E\n\n\n\n\n");
    assert!(document.warnings.is_empty());
    Ok(())
}

#[test]
fn legacy_paragraph_pair_can_straddle_pieces() -> Result<()> {
    for format in [Format::Windows, Format::Os2, Format::Xenix, Format::Dos] {
        let mut text = Text::new(format);
        let mut budget = Budget::default();
        text.legacy(b"one\r", 437, &mut budget)?;
        text.legacy(b"\n\r\ntwo\r", 437, &mut budget)?;
        text.boundary(&mut budget)?;
        text.legacy(b"\nthree\r", 437, &mut budget)?;
        assert_eq!(text.finish(&mut budget)?.text, "one\n\ntwo\n\nthree\n");
    }
    Ok(())
}

#[test]
fn nested_fields_hide_all_instructions_even_in_results() -> Result<()> {
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    text.compressed(b"before \x13IF \x13inner\x14hidden\x15 = 1", &mut budget)?;
    text.utf16(
        "\u{14}yes \u{13}more\u{14}visible".encode_utf16(),
        &mut budget,
    )?;
    text.compressed(b"\x15\x15\x13instruction only\x15 after", &mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "before yes visible after");
    assert!(document.warnings.is_empty());
    Ok(())
}

#[test]
fn a_broken_field_cannot_hide_the_next_story() -> Result<()> {
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    text.compressed(b"\x14body\x13hidden", &mut budget)?;
    text.boundary(&mut budget)?;
    text.boundary(&mut budget)?;
    text.compressed(b"note\x13name\x14\x14 result\x15\x15", &mut budget)?;
    text.boundary(&mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "body\nnote result");
    assert_eq!(document.warnings, [DAMAGED_FIELD]);
    Ok(())
}

#[test]
fn fields_have_a_fixed_nesting_limit() -> Result<()> {
    let mut text = Text::new(Format::Word6);
    let mut budget = Budget::default();
    text.legacy(&[0x13; 64], 1252, &mut budget)?;
    assert!(matches!(
        text.legacy(&[0x13], 1252, &mut budget),
        Err(Error::Limit(_))
    ));
    Ok(())
}

#[test]
fn pieces_preserve_surrogates_diacritics_and_reading_order() -> Result<()> {
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    let source = "català: l·l / español: ñ / a\u{301} / ﬁ\u{a0}Ω / \u{200f}עברית 2, عربي\u{200e} / 中文日本語한글";
    text.utf16(source.encode_utf16(), &mut budget)?;
    text.utf16([0xd83d], &mut budget)?;
    text.compressed(&[], &mut budget)?;
    text.utf16([0xde80, 0xd800, 0xdc00, 0xdbff, 0xdfff], &mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, format!("{source}🚀\u{10000}\u{10ffff}"));
    assert!(document.warnings.is_empty());
    Ok(())
}

#[test]
fn invalid_surrogates_never_consume_the_following_character() -> Result<()> {
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    text.utf16([0xdc00, 0xd800, 0x41, 0xd800, 0xd800], &mut budget)?;
    text.compressed(b"B", &mut budget)?;
    text.utf16([0xd800], &mut budget)?;
    text.boundary(&mut budget)?;
    text.utf16([0xdc00, 0xd800], &mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "��A��B�\n��");
    assert_eq!(document.warnings, [INVALID_UTF16]);
    Ok(())
}

#[test]
fn compressed_bytes_match_the_ms_doc_exceptions_only() -> Result<()> {
    // Code points listed by Microsoft in MS-DOC §2.9.73.
    let exceptions = [
        (0x82, 0x201a),
        (0x83, 0x0192),
        (0x84, 0x201e),
        (0x85, 0x2026),
        (0x86, 0x2020),
        (0x87, 0x2021),
        (0x88, 0x02c6),
        (0x89, 0x2030),
        (0x8a, 0x0160),
        (0x8b, 0x2039),
        (0x8c, 0x0152),
        (0x91, 0x2018),
        (0x92, 0x2019),
        (0x93, 0x201c),
        (0x94, 0x201d),
        (0x95, 0x2022),
        (0x96, 0x2013),
        (0x97, 0x2014),
        (0x98, 0x02dc),
        (0x99, 0x2122),
        (0x9a, 0x0161),
        (0x9b, 0x203a),
        (0x9c, 0x0153),
        (0x9f, 0x0178),
    ];
    for byte in 0u8..=255 {
        let expected = exceptions
            .iter()
            .find(|pair| pair.0 == byte)
            .map_or(u32::from(byte), |pair| pair.1);
        assert_eq!(compressed_character(byte) as u32, expected);
    }
    let mut text = Text::new(Format::Word97);
    let mut budget = Budget::default();
    text.compressed(&[0x80, 0x8e, 0x9e], &mut budget)?;
    text.legacy(&[0x80, 0x8e, 0x9e], 1252, &mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "\u{80}\u{8e}\u{9e}€Žž");
    assert_eq!(document.warnings.len(), 1);
    Ok(())
}

// The expected checksums were computed from the vendor reference files, before
// structural conversion. This recurrence is only a compact regression check.
fn checksum(values: impl Iterator<Item = u32>) -> u64 {
    values.fold(0xcbf29ce484222325, |state, value| {
        (state ^ u64::from(value)).wrapping_mul(0x100000001b3)
    })
}

#[test]
fn every_single_byte_mapping_matches_the_vendor_checksum() {
    let pages = [
        437, 737, 775, 850, 852, 855, 857, 860, 861, 862, 863, 864, 865, 866, 869, 874, 1250, 1251,
        1252, 1253, 1254, 1255, 1256, 1257, 1258, 10000, 10006, 10007, 10010, 10029, 10079, 10081,
        10082,
    ];
    let values = pages.into_iter().flat_map(|page| {
        let table = tables::upper_half(page).unwrap();
        (0..=255).map(move |byte| legacy_character(page, table, byte) as u32)
    });
    assert_eq!(checksum(values), 0x81816062c170f33f);
}

#[test]
fn japanese_codes_match_the_vendor_checksum_including_gaps() {
    let values = (0..=u16::MAX).map(|unit| cp932(unit).map_or(0xffff, u32::from));
    assert_eq!(checksum(values), 0x0d256cca3600a872);
    let sample = [0x93fa, 0x967b, 0x8cea, 0x82d0, 0x834a, 0xb6, 0x8160, 0x8740];
    let actual: String = sample
        .into_iter()
        .map(|unit| cp932(unit).unwrap())
        .collect();
    assert_eq!(actual, "日本語ひカｶ～①");
    for invalid in [
        0x80, 0x81, 0xa0, 0xfd, 0x4141, 0x813f, 0x817f, 0xf040, 0xfc4c,
    ] {
        assert_eq!(cp932(invalid), None);
    }
}

#[test]
fn legacy_code_pages_distinguish_scripts() -> Result<()> {
    let samples: &[(u16, &[u8], &str)] = &[
        (437, b"Espa\xa4ol", "Español"),
        (864, b"%", "٪"),
        (874, b"\xe4\xb7\xc2", "ไทย"),
        (1250, b"\xa3\xf3d\x9f", "Łódź"),
        (1251, b"\xcf\xf0\xe8\xe2\xe5\xf2", "Привет"),
        (1252, b"L\xb7l\xfacia", "L·lúcia"),
        (1253, b"\xc5\xeb\xeb\xdc\xe4\xe1", "Ελλάδα"),
        (1254, b"\xdd\xe7", "İç"),
        (1255, b"\xf9\xec\xe5\xed", "שלום"),
        (1256, b"\xda\xd1\xc8\xed", "عربي"),
        (1257, b"R\xeega", "Rīga"),
        (1258, b"a\xec", "a\u{301}"),
        (10000, b"caf\x8e", "café"),
    ];
    for &(page, bytes, expected) in samples {
        let mut text = Text::new(Format::Word6);
        let mut budget = Budget::default();
        text.legacy(bytes, page, &mut budget)?;
        let document = text.finish(&mut budget)?;
        assert_eq!(document.text, expected);
        if matches!(page, 864 | 1255 | 1256) {
            assert_eq!(document.warnings, [READING_ORDER]);
        } else {
            assert!(document.warnings.is_empty());
        }
    }
    Ok(())
}

#[test]
fn private_glyphs_survive_and_unrecognized_controls_are_reported() -> Result<()> {
    let mut budget = Budget::default();
    let mut text = Text::new(Format::Word97);
    text.utf16(
        "A\0\u{1b}\u{e000}\u{100000}\u{fffd}".encode_utf16(),
        &mut budget,
    )?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "A\u{e000}\u{100000}\u{fffd}");
    assert_eq!(document.warnings.len(), 2);
    Ok(())
}

#[test]
fn legacy_unknowns_and_damaged_bytes_are_explicit() -> Result<()> {
    let mut budget = Budget::default();
    let mut text = Text::new(Format::Word6);
    assert!(matches!(
        text.legacy(b"abc", 0, &mut budget),
        Err(Error::Unsupported(_))
    ));
    text.legacy(b"x\x81\x8d\x90y", 1252, &mut budget)?;
    let document = text.finish(&mut budget)?;
    assert_eq!(document.text, "x���y");
    assert_eq!(document.warnings.len(), 1);
    for (format, expected) in [(Format::Mac, "¤"), (Format::Word6, "€")] {
        let mut text = Text::new(format);
        text.legacy(&[0xdb], 10000, &mut budget)?;
        let document = text.finish(&mut budget)?;
        assert_eq!(document.text, expected);
        assert_eq!(document.warnings.len(), 1);
    }
    Ok(())
}

#[test]
fn text_limits_apply_before_writing() -> Result<()> {
    let mut budget = Budget::default();
    budget.remaining.output_bytes = 4;
    let mut text = Text::new(Format::Word97);
    text.utf16("🚀".encode_utf16(), &mut budget)?;
    assert_eq!(text.compressed(b"!", &mut budget), Err(OUTPUT_LIMIT));
    assert_eq!(text.document.text, "🚀");
    let mut text = Text::new(Format::Word97);
    budget.remaining.allocation_bytes = 0;
    assert!(matches!(
        text.compressed(b"!", &mut budget),
        Err(Error::Limit(_))
    ));
    budget.remaining.work = 1;
    assert!(matches!(
        text.utf16([32], &mut budget),
        Err(Error::Limit(_))
    ));
    let mut budget = Budget {
        cancelled: &|| true,
        ..Budget::default()
    };
    assert_eq!(text.compressed(b"!", &mut budget), Err(Error::Cancelled));
    Ok(())
}

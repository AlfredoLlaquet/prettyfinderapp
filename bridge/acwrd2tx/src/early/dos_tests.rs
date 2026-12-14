//! Documents assembled from known text, with separate formatting records.
use super::*;

fn sample(text: &[u8], version: u8, style: &[u8], page: u16) -> Vec<u8> {
    assert!(!text.is_empty() && text.len() <= 128);
    let mut data = vec![0; 6 * 128];
    data[..6].copy_from_slice(b"\x31\xbe\0\0\0\xab");
    let end = 128 + text.len();
    data[14..18].copy_from_slice(&(end as u32).to_le_bytes());
    data[18..30].copy_from_slice(&[3, 0, 4, 0, 4, 0, 5, 0, 5, 0, 5, 0]);
    data[30..30 + style.len()].copy_from_slice(style);
    data[98..101].copy_from_slice(b"tty");
    data[106] = 6;
    data[116] = version;
    data[117] = 1;
    data[118] = 4;
    data[120] = 4;
    data[124] = 5;
    data[126..128].copy_from_slice(&page.to_le_bytes());
    data[128..end].copy_from_slice(text);
    data[end..256].fill(0xdc);
    for (start, to) in [(256, end), (384, end + 1)] {
        data[start] = 128;
        data[start + 4..start + 8].copy_from_slice(&(to as u32).to_le_bytes());
        data[start + 8..start + 10].fill(0xff);
        data[start + 127] = 1;
    }
    data
}

fn read(data: &[u8]) -> Result<Document> {
    parse(data, &mut Budget::default())
}

#[test]
fn revision_four_and_seven_recover_only_the_text_runs() {
    for version in [4, 7] {
        let data = sample(b"caf\x82\tA\r\nB\r\n", version, b"C:\\DOCS\\DEMO.STY", 437);
        let document = read(&data).unwrap();
        assert_eq!(document.format, Format::Dos);
        assert_eq!(document.text, "café\tA\nB\n");
        assert!(!document.warnings.is_empty());
    }
}

#[test]
fn sco_word_reconciles_an_unterminated_paragraph_with_the_character_runs() {
    let data = sample(b"A\r\n\r\nLast  ", 5, b"normal.stx", 8859);
    let document = read(&data).unwrap();
    assert_eq!(document.format, Format::Xenix);
    assert_eq!(document.text, "A\n\nLast  ");
    assert!(!document.warnings.is_empty());
}

#[test]
fn sco_word_needs_more_than_a_style_sheet_name() {
    let original = sample(b"Line\r\nEnd", 5, b"normal.stx", 8859);
    for (offset, value) in [
        (96, 9),
        (106, 7),
        (116, 4),
        (117, 3),
        (126, 0),
        (128, 128),
        (256, 127),
        (260, 138),
        (383, 21),
        (388, 137),
        (511, 0),
    ] {
        let mut data = original.clone();
        data[offset] = value;
        assert!(read(&data).is_err(), "offset {offset}");
    }
    assert!(read(&original[..767]).is_err());
}

#[test]
fn new_dos_layouts_reject_ambiguous_boundaries_and_partial_saves() {
    for version in [4, 7] {
        let original = sample(b"Letters\r\n", version, b"A.STY", 437);
        for (offset, value) in [
            (14, 127),
            (22, 5),
            (96, 1),
            (106, 9),
            (116, 6),
            (117, 3),
            (256, 0),
            (260, 140),
            (383, 0),
            (388, 139),
            (511, 255),
        ] {
            let mut data = original.clone();
            data[offset] = value;
            assert!(read(&data).is_err(), "offset {offset}");
        }
        let mut budget = Budget::default();
        budget.remaining.work = 384;
        assert!(matches!(
            parse(&original, &mut budget),
            Err(Error::Limit(_))
        ));
    }
}

#[test]
fn detached_styles_require_the_word_directory_and_a_complete_pair_of_maps() {
    for version in [4, 5, 7] {
        let data = sample(b"Gr\x81\xe1e", version, b"", 850);
        assert_eq!(read(&data).unwrap().text, "Grüße");
        for (offset, value) in [(96, 7), (106, 0), (118, 9), (120, 0), (124, 3), (127, 0)] {
            let mut damaged = data.clone();
            damaged[offset] = value;
            assert!(read(&damaged).is_err());
        }
    }
}

#[test]
fn early_printer_name_differs_from_writes_page_count() {
    let mut data = sample(b"First\r\nLast\r\n\x0c", 0, b"", 0);
    data[96..128].fill(0);
    data[96..101].copy_from_slice(b"PLAIN");
    data[28] = 6;
    assert_eq!(read(&data).unwrap().text, "First\nLast\n\n");
    data[96..98].copy_from_slice(&6u16.to_le_bytes());
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
    data[96..106].fill(0);
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
}

#[test]
fn german_style_sheets_still_require_the_directory_and_both_formatting_maps() {
    for (version, page) in [(5, 437), (7, 850)] {
        let data = sample(b"Gr\x81\xe1e\r\n", version, b"BEISPIEL.DFV", page);
        let document = read(&data).unwrap();
        assert_eq!(document.format, Format::Dos);
        assert_eq!(document.text, "Grüße\n");
        assert!(!document.warnings.is_empty());
        for (offset, value) in [
            (41, b'X'),
            (96, 7),
            (106, 0),
            (116, 0),
            (116, 4),
            (117, 3),
            (120, 0),
            (127, 0),
            (260, 128),
            (383, 0),
            (388, 128),
            (511, 0),
        ] {
            let mut damaged = data.clone();
            damaged[offset] = value;
            assert!(read(&damaged).is_err(), "offset {offset}");
        }
        let mut incomplete = data;
        incomplete[106..116].fill(0);
        incomplete[118..126].fill(0);
        incomplete[256..].fill(0);
        assert!(matches!(read(&incomplete), Err(Error::Unsupported(_))));
    }
}

//! Independently written text and minimal layouts. No downloaded prose is embedded.
use super::*;

fn read(data: &[u8]) -> Result<Document> {
    parse(data, &mut Budget::default())
}

fn windows_file(stories: [&[u8]; 5]) -> Vec<u8> {
    let mut data = vec![0; 384];
    data[..4].copy_from_slice(&[0xdb, 0xa5, 45, 0]);
    data[6..8].copy_from_slice(&0x0409u16.to_le_bytes());
    data[24..28].copy_from_slice(&384u32.to_le_bytes());
    for (index, story) in stories.iter().enumerate() {
        let start = 52 + 4 * index;
        data[start..start + 4].copy_from_slice(&(story.len() as u32).to_le_bytes());
        data.extend_from_slice(story);
    }
    if stories[1..].iter().any(|s| !s.is_empty()) {
        data.extend_from_slice(b"\r\n");
    }
    let end = (data.len() as u32).to_le_bytes();
    data[28..32].copy_from_slice(&end);
    data[32..36].copy_from_slice(&end);
    data
}

#[test]
fn windows_separates_stories_and_skips_macros_comments_and_field_instructions() {
    let mut data = windows_file([
        b"one\t\x13unseen\x14two\x15\r\n",
        b"note\r\n",
        b"header\r\n",
        b"macro\r\n",
        b"comment\r\n",
    ]);
    for prefix in [[0x9b, 0xa5, 33, 0], [0xdb, 0xa5, 45, 0]] {
        data[..4].copy_from_slice(&prefix);
        data[10] = 1; // A template uses the same text layout.
        let result = read(&data).unwrap();
        assert_eq!(result.format, Format::Windows);
        assert_eq!(result.text, "one\ttwo\nnote\nheader\n");
        assert!(!result.warnings.is_empty());
    }
}

#[test]
fn windows_refuses_to_guess_at_encryption_edits_and_out_of_range_counts() {
    let mut data = windows_file([b"old\r\n", b"", b"", b"", b""]);
    data[11] = 1;
    assert_eq!(read(&data), Err(Error::Encrypted));
    data[11] = 0;
    data[10] = 4;
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
    data[10] = 0;
    data[0x122] = 1;
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
    data[0x122] = 0;
    data[52..56].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(read(&data), Err(BAD_RANGE));
}

#[test]
fn windows_language_is_an_inference() {
    let mut data = windows_file([b"caf\xe9\r\n", b"", b"", b"", b""]);
    assert_eq!(read(&data).unwrap().text, "café\n");
    data[6..8].fill(0);
    assert_eq!(read(&data), Err(UNKNOWN_ENCODING));
}

fn dos_file() -> Vec<u8> {
    let mut data = vec![0; 512];
    data[..6].copy_from_slice(&[0x31, 0xbe, 0, 0, 0, 0xab]);
    data[14] = 134;
    data[18] = 2;
    data[20] = 3;
    data[22] = 3;
    data[30..35].copy_from_slice(b"A.STY");
    data[116] = 5;
    data[126..128].copy_from_slice(&437u16.to_le_bytes());
    data[128..134].copy_from_slice(b"caf\x82\r\n");
    data[134..138].copy_from_slice(b"junk");
    data
}

#[test]
fn dos_respects_code_page_and_document_end() {
    let mut data = dos_file();
    let result = read(&data).unwrap();
    assert_eq!(result.format, Format::Dos);
    assert_eq!(result.text, "café\n");
    data[126..128].fill(0);
    assert_eq!(read(&data), Err(UNKNOWN_ENCODING));
    data[131] = b'e';
    data[116] = 0;
    assert_eq!(read(&data).unwrap().text, "cafe\n");
}

#[test]
fn dos_declines_a_separate_note_table() {
    let mut data = dos_file();
    data[22] = 4;
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
}

#[test]
fn dos_rejects_ambiguous_headers_printer_data_and_autosaves() {
    for (offset, value) in [(96, 7), (2, 3), (117, 2), (116, 255), (34, b'X')] {
        let mut data = dos_file();
        data[offset] = value;
        assert!(matches!(read(&data), Err(Error::Unsupported(_))));
    }
    let mut data = dos_file();
    data[30..96].fill(0);
    assert!(matches!(read(&data), Err(Error::Unsupported(_))));
}

fn mac_file() -> Vec<u8> {
    let mut data = vec![0; 256];
    data[..4].copy_from_slice(&[0xfe, 0x37, 0, 35]);
    data[20..24].copy_from_slice(&256u32.to_be_bytes());
    data[24..28].copy_from_slice(&265u32.to_be_bytes());
    data[36..40].copy_from_slice(&5u32.to_be_bytes());
    data[40..44].copy_from_slice(&3u32.to_be_bytes());
    data.extend_from_slice(b"caf\x8e\rHi\r\r");
    data
}

#[test]
fn mac_data_fork_is_bounded_even_when_resource_bytes_look_like_text() {
    let data = mac_file();
    let mut container = vec![0; 128];
    container[1..3].copy_from_slice(&[1, b'X']);
    container[65..73].copy_from_slice(b"WDBNMSWD");
    container[83..87].copy_from_slice(&(data.len() as u32).to_be_bytes());
    container[87..91].copy_from_slice(&5u32.to_be_bytes());
    container.extend_from_slice(&data);
    container.resize(512, 0);
    container.extend_from_slice(b"other");
    let result = read(&container).unwrap();
    assert_eq!(result.format, Format::Mac);
    assert_eq!(result.text, "café\nHi\n");
    container[83..87].copy_from_slice(&264u32.to_be_bytes());
    assert!(matches!(read(&container), Err(Error::Malformed(_))));
}

fn edited_mac_file() -> Vec<u8> {
    let mut data = mac_file();
    data[10] = 0x20;
    data[36..40].copy_from_slice(&7u32.to_be_bytes());
    data[40..44].fill(0);
    data[256..265].copy_from_slice(b"OLD!!end\r");
    data.extend_from_slice(b"new");
    data[0xac..0xb0].copy_from_slice(&268u32.to_be_bytes());
    data[0xb0..0xb2].copy_from_slice(&36u16.to_be_bytes());
    data.extend_from_slice(&[1, 0, 2, 0, 0, 2, 0, 28]);
    for value in [0u32, 3, 7] {
        data.extend_from_slice(&value.to_be_bytes());
    }
    for value in [265u32, 261] {
        data.extend_from_slice(&[0; 2]);
        data.extend_from_slice(&value.to_be_bytes());
        data.extend_from_slice(&[0; 2]);
    }
    data
}

#[test]
fn mac_reads_fast_save_in_logical_order_without_deleted_bytes() {
    let mut data = edited_mac_file();
    for version in [28, 35] {
        data[3] = version;
        assert_eq!(read(&data).unwrap().text, "newend\n");
    }
    data[0xb0..0xb2].fill(0);
    assert_eq!(read(&data), Err(BAD_PIECES));
}

#[test]
fn mac_does_not_read_through_broken_piece_references() {
    let original = edited_mac_file();
    for i in 2..original.len() {
        assert!(read(&original[..i]).is_err());
    }
    for (index, value) in [(269, 255), (279, 1), (283, 8), (292, 0), (298, 255)] {
        let mut data = original.clone();
        data[index] = value;
        assert!(matches!(read(&data), Err(Error::Malformed(_))));
    }
    let mut budget = Budget::default();
    budget.remaining.allocation_bytes = 6;
    assert!(matches!(
        parse(&original, &mut budget),
        Err(Error::Limit(_))
    ));
}

#[test]
fn early_mac_requires_corroborating_character_run_boundaries() {
    let mut data = vec![0; 512];
    data[..6].copy_from_slice(&[0xfe, 0x32, 0, 0, 0xab, 0]);
    data[17] = 131;
    data[19] = 3;
    data[29] = 4;
    data[128..131].copy_from_slice(b"Hi\r");
    data[259] = 128;
    data[263] = 131;
    data[383] = 1;
    assert_eq!(read(&data).unwrap().text, "Hi\n");
    data[263] = 132;
    assert_eq!(read(&data), Err(BAD_RANGE));
}

#[test]
fn refuse_unverified_signatures() {
    for bytes in [
        &[0x9c, 0xa5, 0, 0][..],
        &[0xfe, 0x32, 0, 0xc1],
        &[0xfe, 0x37, 0, 0xa4],
        &[0, 5, 0x16, 7],
    ] {
        assert!(matches!(read(bytes), Err(Error::Unsupported(_))));
    }
    assert_eq!(read(b"not a document"), Err(Error::Unknown));
}

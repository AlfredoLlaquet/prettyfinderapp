//! Small synthetic containers with independently chosen layouts and payloads.
//! These verify the container reader, not the output of any historical writer.
use super::*;

fn put16(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn put32(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn entry(bytes: &mut [u8], at: usize, name: &str, kind: u8, first: u32, length: usize) {
    let name_units = name.encode_utf16().count();
    for (index, unit) in name.encode_utf16().enumerate() {
        put16(bytes, at + 2 * index, unit);
    }
    put16(bytes, at + 2 * name_units, 0);
    put16(bytes, at + 64, 2 * (1 + name_units) as u16);
    bytes[at + 66] = kind;
    bytes[at + 67] = 1;
    for offset in [68, 72, 76] {
        put32(bytes, at + offset, FREE);
    }
    put32(bytes, at + 116, first);
    put32(bytes, at + 120, length as u32);
}

/// Sector zero contains the FAT. The directory begins at sector one.
fn blank(size: usize, count: usize) -> Vec<u8> {
    let mut bytes = vec![0; (1 + count) * size];
    bytes[..8].copy_from_slice(SIGNATURE);
    put16(&mut bytes, 24, 0x3e);
    put16(&mut bytes, 26, if size == 512 { 3 } else { 4 });
    put16(&mut bytes, 28, 0xfffe);
    put16(&mut bytes, 30, if size == 512 { 9 } else { 12 });
    put16(&mut bytes, 32, 6);
    put32(&mut bytes, 40, u32::from(size == 4096));
    put32(&mut bytes, 44, 1);
    put32(&mut bytes, 48, 1);
    put32(&mut bytes, 56, 4096);
    put32(&mut bytes, 60, END);
    put32(&mut bytes, 68, END);
    bytes[80..512].fill(0xff);
    bytes[size..size * 2].fill(0xff);
    put32(&mut bytes, size, FAT_SECTOR);
    put32(&mut bytes, size + 4, END);
    entry(&mut bytes, 2 * size, "Root Entry", 5, END, 0);
    bytes
}

/// The mini stream uses physical sectors 4, 3. Its last mini sector
/// precedes mini sector 1 in the user's stream. Padding must stay hidden.
fn small(size: usize) -> Vec<u8> {
    let mut bytes = blank(size, 5);
    put32(&mut bytes, 60, 2);
    put32(&mut bytes, 64, 1);
    put32(&mut bytes, size + 8, END);
    put32(&mut bytes, size + 12, END);
    put32(&mut bytes, size + 16, 3);
    let root = 2 * size;
    put32(&mut bytes, root + 76, 1);
    put32(&mut bytes, root + 116, 4);
    put32(&mut bytes, root + 120, (size + 64) as u32);
    let first = (size / 64) as u32;
    entry(&mut bytes, root + 128, "1Table", 2, first, 67);
    bytes[3 * size..4 * size].fill(0xff);
    put32(&mut bytes, 3 * size + 4, END);
    put32(&mut bytes, 3 * size + 4 * first as usize, 1);
    bytes[4 * size..4 * size + 64].fill(b'A');
    bytes[5 * size + 64..5 * size + 68].copy_from_slice(b"BCDX");
    bytes
}

fn large(size: usize, length: usize) -> Vec<u8> {
    let pages = length.div_ceil(size);
    let mut bytes = blank(size, 2 + pages);
    put32(&mut bytes, 2 * size + 76, 1);
    entry(
        &mut bytes,
        2 * size + 128,
        "WordDocument",
        2,
        (pages + 1) as u32,
        length,
    );
    for step in 0..pages {
        let id = (pages + 1) - step;
        let next = if id == 2 { END } else { (id - 1) as u32 };
        put32(&mut bytes, size + 4 * id, next);
        bytes[(id + 1) * size..(id + 2) * size].fill(1 + step as u8);
    }
    bytes
}

fn open(data: &[u8]) -> Result<Compound<'_>> {
    Compound::open(data, &mut Budget::default())
}

fn rejects(data: &[u8]) {
    assert!(matches!(open(data), Err(Error::Malformed(_))));
}

#[test]
fn fragmented_mini_streams_and_padding() {
    for size in [512, 4096] {
        let data = small(size);
        let file = open(&data).unwrap();
        assert!(file.contains("1TABLE"));
        let mut budget = Budget::default();
        let text = file.stream("1Table", &mut budget).unwrap();
        assert_eq!(text, [vec![b'A'; 64], b"BCD".to_vec()].concat());
        assert!(!file.contains("0Table"));
        assert!(file.stream("0Table", &mut budget).is_err());
    }
}

#[test]
fn fragmented_regular_streams_and_exact_cutoff() {
    for size in [512, 4096] {
        for length in [4096, 4097, 8192] {
            let data = large(size, length);
            let file = open(&data).unwrap();
            let text = file.stream("worddocument", &mut Budget::default()).unwrap();
            assert_eq!(text.len(), length);
            for (index, &byte) in text.iter().enumerate() {
                assert_eq!(byte, (1 + index / size) as u8);
            }
        }
    }
}

#[test]
fn version_three_ignores_historical_uninitialized_high_word() {
    for size in [512, 4096] {
        let mut data = small(size);
        put32(&mut data, size * 2 + 128 + 124, 1);
        if size == 512 {
            assert!(open(&data).unwrap().contains("1Table"));
        } else {
            rejects(&data);
        }
    }
}

#[test]
fn traverses_root_siblings_across_directory_pages_but_skips_children_and_orphans() {
    let mut data = blank(512, 3);
    put32(&mut data, 516, 2);
    put32(&mut data, 520, END);
    put32(&mut data, 1024 + 76, 1);
    entry(&mut data, 1152, "ObjectPool", 1, 0, 0);
    put32(&mut data, 1152 + 68, 4);
    put32(&mut data, 1152 + 76, 2);
    entry(&mut data, 1280, "WordDocument", 2, END, 0);
    entry(&mut data, 1408, "Orphan", 2, END, 0);
    entry(&mut data, 1536, "Visible", 2, END, 0);
    let file = open(&data).unwrap();
    assert!(!file.contains("WordDocument"));
    assert!(!file.contains("Orphan"));
    assert!(!file.contains("ObjectPool"));
    assert!(file
        .stream("visible", &mut Budget::default())
        .unwrap()
        .is_empty());
}

#[test]
fn reads_a_fat_that_extends_beyond_the_header() {
    // At 13,953 sectors, the first 109 FAT pages are one link short.
    // The final FAT page is at sector 109, the DIFAT extension at 110.
    let mut data = blank(512, 13_953);
    put32(&mut data, 44, 110);
    put32(&mut data, 48, 13_952);
    put32(&mut data, 68, 110);
    put32(&mut data, 72, 1);
    data[512..112 * 512].fill(0xff);
    for id in 0..109 {
        put32(&mut data, 76 + 4 * id, id as u32);
        put32(&mut data, 512 + 4 * id, FAT_SECTOR);
    }
    put32(&mut data, 512 + 4 * 109, FAT_SECTOR);
    put32(&mut data, 512 + 4 * 110, DIFAT_SECTOR);
    put32(&mut data, 111 * 512, 109);
    put32(&mut data, 112 * 512 - 4, END);
    put32(&mut data, 110 * 512, END);
    entry(&mut data, 13_953 * 512, "Root Entry", 5, END, 0);
    assert!(open(&data).is_ok());
    put32(&mut data, 112 * 512 - 4, 110);
    rejects(&data);
    put32(&mut data, 112 * 512 - 4, END);
    put32(&mut data, 111 * 512, 0);
    rejects(&data);
}

#[test]
fn detects_bad_sibling_links_names_and_duplicate_streams() {
    let mut data = small(512);
    let first = 1152;
    for link in [0, 1, 5, END] {
        put32(&mut data, first + 72, link);
        rejects(&data);
    }
    put32(&mut data, first + 72, 2);
    entry(&mut data, 1280, "1TABLE", 2, END, 0);
    rejects(&data);
    put32(&mut data, first + 72, FREE);
    for length in [0, 1, 2, 5, 66, 0xffff] {
        put16(&mut data, first + 64, length);
        rejects(&data);
    }
    put16(&mut data, first + 64, 14);
    put16(&mut data, first + 12, 1);
    rejects(&data);
}

#[test]
fn rejects_broken_chains_and_sector_reuse() {
    for (offset, value) in [
        (44, u32::MAX),
        (64, u32::MAX),
        (72, u32::MAX),
        (76, 100),
        (512, END),
        (516, 1),
        (520, 3),
        (528, 4),
        (528, END),
        (1152 + 116, 9),
        (1536 + 4, 8),
        (1536 + 32, FREE),
    ] {
        let mut data = small(512);
        put32(&mut data, offset, value);
        rejects(&data);
    }
    for first in [0, 1, 8] {
        let mut data = large(512, 4096);
        put32(&mut data, 1152 + 116, first);
        rejects(&data);
    }
    let mut data = small(512);
    put32(&mut data, 1152 + 72, 2);
    entry(&mut data, 1280, "Other", 2, 1, 1);
    rejects(&data);
}

#[test]
fn truncated_and_mislabeled_containers() {
    let data = small(512);
    for end in 0..data.len() {
        assert!(open(&data[..end]).is_err());
    }
    for (offset, value) in [(26, 4), (28, 0xfeff), (30, 63), (32, 7), (40, 1), (56, 512)] {
        let mut damaged = data.clone();
        put16(&mut damaged, offset, value);
        rejects(&damaged);
    }
}

#[test]
fn respects_memory_work_and_cancellation_during_open_and_copy() {
    let data = large(512, 8192);
    let mut budget = Budget::default();
    budget.remaining.allocation_bytes = 16;
    assert!(matches!(
        Compound::open(&data, &mut budget),
        Err(Error::Limit(_))
    ));
    let file = open(&data).unwrap();
    assert!(matches!(
        file.stream("WordDocument", &mut budget),
        Err(Error::Limit(_))
    ));
    let mut budget = Budget::default();
    budget.remaining.work = 1;
    assert!(matches!(
        Compound::open(&data, &mut budget),
        Err(Error::Limit(_))
    ));
    let mut budget = Budget {
        cancelled: &|| true,
        ..Budget::default()
    };
    assert!(matches!(
        Compound::open(&data, &mut budget),
        Err(Error::Cancelled)
    ));
    assert_eq!(
        file.stream("WordDocument", &mut budget),
        Err(Error::Cancelled)
    );
}

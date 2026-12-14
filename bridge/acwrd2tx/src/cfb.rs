//! Read only the top-level streams of a Microsoft Compound File Binary document.
//!
//! The layout follows [MS-CFB](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/),
//! sections 2.1–2.7. The file allocation table (FAT) links physical sectors.
//! The double-indirect file allocation table (DIFAT) lists the sectors that hold that FAT.
//! A second, smaller FAT links 64-byte sectors inside the root's mini stream.
//!
//! Each sector may be claimed once. This checks cycles and overlapping chains
//! without walking a chain twice. The directory's sibling links determine which
//! streams are visible. Never scan free records or descend into embedded storage.
//! Only the named stream's declared bytes are copied out of the original file.

use crate::bytes::{range, u16le, u32le};
use crate::{Budget, Error, Result};

#[cfg(test)]
mod tests;

const SIGNATURE: &[u8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";
const FREE: u32 = 0xffff_ffff;
const END: u32 = 0xffff_fffe;
const FAT_SECTOR: u32 = 0xffff_fffd;
const DIFAT_SECTOR: u32 = 0xffff_fffc;
const MINI_SIZE: usize = 64;
const CUTOFF: usize = 4096;
const RECORD_SIZE: usize = 128;
const BAD_COUNT: Error = Error::Malformed("The compound file gives an impossible sector count.");
const BAD_LINK: Error = Error::Malformed("A sector link points outside the compound file.");
const BAD_RECORD: Error = Error::Malformed("The compound file directory is inconsistent.");

fn product(a: usize, b: usize) -> Result<usize> {
    a.checked_mul(b).ok_or(BAD_COUNT)
}

fn buffer<T>(count: usize, budget: &mut Budget<'_>) -> Result<Vec<T>> {
    budget.allocate(product(count, std::mem::size_of::<T>())?)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(count)
        .map_err(|_| Error::Limit("There is not enough memory to read this compound file."))?;
    Ok(result)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Use {
    Unclaimed,
    Fat,
    Difat,
    Chain,
}

struct Sector<'a> {
    bytes: &'a [u8],
    next: u32,
    usage: Use,
}

impl<'a> Sector<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            next: FREE,
            usage: Use::Unclaimed,
        }
    }

    fn claim(&mut self, usage: Use) -> Result<&'a [u8]> {
        if self.usage != Use::Unclaimed {
            return Err(Error::Malformed(
                "The compound file uses a sector more than once.",
            ));
        }
        self.usage = usage;
        Ok(self.bytes)
    }
}

/// Retain references to complete sectors, in logical order. Version 3 does
/// not store the size of its directory, so only that chain has no count.
fn chain<'a>(
    sectors: &mut [Sector<'a>],
    mut id: u32,
    count: Option<usize>,
    budget: &mut Budget<'_>,
) -> Result<Vec<&'a [u8]>> {
    let maximum = count.unwrap_or(sectors.len());
    if maximum > sectors.len() {
        return Err(BAD_COUNT);
    }
    // Some writers leave the starting location of an absent stream unset.
    if count == Some(0) {
        return Ok(Vec::new());
    }
    let mut pages = buffer(maximum, budget)?;
    while id != END {
        budget.charge(16)?;
        if pages.len() >= maximum {
            return Err(BAD_COUNT);
        }
        let sector = sectors.get_mut(id as usize).ok_or(BAD_LINK)?;
        pages.push(sector.claim(Use::Chain)?);
        id = sector.next;
    }
    if count.is_some_and(|expected| pages.len() != expected) {
        return Err(Error::Malformed(
            "A sector chain ends before the declared stream size.",
        ));
    }
    Ok(pages)
}

/// The FAT can have unused entries at the end. Only existing sectors receive links.
fn set_links(sectors: &mut [Sector<'_>], pages: &[&[u8]], budget: &mut Budget<'_>) -> Result<()> {
    let mut remaining = sectors.iter_mut();
    for page in pages {
        budget.charge(page.len())?;
        for entry in page.chunks_exact(4) {
            let Some(sector) = remaining.next() else {
                return Ok(());
            };
            sector.next = u32le(entry, 0)?;
            if (sector.usage == Use::Fat && sector.next != FAT_SECTOR)
                || (sector.usage == Use::Difat && sector.next != DIFAT_SECTOR)
            {
                return Err(Error::Malformed(
                    "An allocation table sector has the wrong marker.",
                ));
            }
        }
    }
    if remaining.len() != 0 {
        return Err(BAD_COUNT);
    }
    Ok(())
}

fn read_fat(header: &[u8], sectors: &mut [Sector<'_>], budget: &mut Budget<'_>) -> Result<()> {
    let fat_count = u32le(header, 44)? as usize;
    let extension_count = u32le(header, 72)? as usize;
    if fat_count == 0 || fat_count > sectors.len() || extension_count > sectors.len() - fat_count {
        return Err(BAD_COUNT);
    }

    // The first 109 locations always occupy bytes 76 through 511, even in
    // version 4. Each extension reserves its last four bytes for the next link.
    let mut locations = range(header, 76, 436)?;
    let mut next = u32le(header, 68)?;
    let mut pages = buffer(fat_count, budget)?;
    for page_index in 0..=extension_count {
        budget.charge(locations.len())?;
        for location in locations.chunks_exact(4).take(fat_count - pages.len()) {
            let id = u32le(location, 0)? as usize;
            pages.push(sectors.get_mut(id).ok_or(BAD_LINK)?.claim(Use::Fat)?);
        }
        if page_index < extension_count {
            let extension = sectors
                .get_mut(next as usize)
                .ok_or(BAD_LINK)?
                .claim(Use::Difat)?;
            let end = extension.len().checked_sub(4).ok_or(BAD_COUNT)?;
            locations = range(extension, 0, end)?;
            next = u32le(extension, end)?;
        }
    }
    if pages.len() != fat_count || (extension_count != 0 && next != END) {
        return Err(BAD_COUNT);
    }
    set_links(sectors, &pages, budget)
}

// Section 2.6.3 specifically allows readers to ignore stale high bits in
// historical version 3 files. In version 4 those bits really are part of the size.
fn length(record: &[u8], sector_size: usize, input_size: usize) -> Result<usize> {
    let low = u32le(record, 120)? as u64;
    let high = if sector_size == 4096 {
        u32le(record, 124)? as u64
    } else {
        0
    };
    let size = usize::try_from((high << 32) | low).map_err(|_| BAD_COUNT)?;
    if size > input_size {
        return Err(BAD_COUNT);
    }
    Ok(size)
}

fn mini_sectors<'a>(
    header: &[u8],
    root: &[u8],
    sectors: &mut [Sector<'a>],
    budget: &mut Budget<'_>,
) -> Result<Vec<Sector<'a>>> {
    let size = header.len();
    let bytes = length(root, size, product(size, sectors.len())?)?;
    if bytes % MINI_SIZE != 0 {
        return Err(Error::Malformed(
            "The mini stream ends inside a mini sector.",
        ));
    }
    let links = chain(
        sectors,
        u32le(header, 60)?,
        Some(u32le(header, 64)? as usize),
        budget,
    )?;
    let pages = chain(
        sectors,
        u32le(root, 116)?,
        Some(bytes.div_ceil(size)),
        budget,
    )?;
    let count = bytes / MINI_SIZE;
    if count > product(links.len(), size / 4)? {
        return Err(BAD_COUNT);
    }
    let mut mini = buffer(count, budget)?;
    for page in pages {
        budget.charge(page.len() / MINI_SIZE)?;
        for chunk in page.chunks_exact(MINI_SIZE).take(count - mini.len()) {
            mini.push(Sector::new(chunk));
        }
    }
    set_links(&mut mini, &links, budget)?;
    Ok(mini)
}

// All Word stream names used here are ASCII. Fold that alphabet only and
// compare other UTF-16 code units literally, without a locale dependency.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Name([u16; 31]);

impl Name {
    fn from_units(units: impl Iterator<Item = u16>) -> Option<Self> {
        let mut name = Self([0; 31]);
        for (index, unit) in units.enumerate() {
            if unit == 0 {
                return None;
            }
            *name.0.get_mut(index)? = match unit {
                97..=122 => unit - 32,
                _ => unit,
            };
        }
        Some(name)
    }

    fn read(record: &[u8]) -> Result<Self> {
        let length = u16le(record, 64)? as usize;
        if !(4..=64).contains(&length) || length % 2 != 0 || u16le(record, length - 2)? != 0 {
            return Err(BAD_RECORD);
        }
        let units = range(record, 0, length - 2)?
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]));
        Self::from_units(units).ok_or(BAD_RECORD)
    }
}

struct Stream<'a> {
    name: Name,
    length: usize,
    pages: Vec<&'a [u8]>,
}

pub(crate) struct Compound<'a> {
    streams: Vec<Stream<'a>>,
}

impl<'a> Compound<'a> {
    pub(crate) fn open(data: &'a [u8], budget: &mut Budget<'_>) -> Result<Self> {
        budget.charge(512)?;
        if !data.starts_with(SIGNATURE) {
            return Err(Error::Unknown);
        }
        let size = match (u16le(data, 26)?, u16le(data, 30)?) {
            (3, 9) => 512,
            (4, 12) => 4096,
            _ => {
                return Err(Error::Malformed(
                    "The compound file has an invalid sector size or version.",
                ))
            }
        };
        let header = range(data, 0, size)?;
        if u16le(header, 28)? != 0xfffe
            || u16le(header, 32)? != 6
            || u32le(header, 56)? != CUTOFF as u32
        {
            return Err(Error::Malformed(
                "The compound file header has invalid allocation settings.",
            ));
        }
        if data.len() < 3 * size || data.len() % size != 0 {
            return Err(Error::Malformed(
                "The compound file has missing or incomplete sectors.",
            ));
        }
        let count = data.len() / size - 1;
        budget.charge(product(count, 16)?)?;
        let mut sectors = buffer(count, budget)?;
        sectors.extend(data.chunks_exact(size).skip(1).map(Sector::new));
        read_fat(header, &mut sectors, budget)?;

        let directory_count = u32le(header, 40)? as usize;
        let expected = match (size, directory_count) {
            (512, 0) => None,
            (4096, n) if n > 0 => Some(n),
            _ => return Err(BAD_COUNT),
        };
        let directory = chain(&mut sectors, u32le(header, 48)?, expected, budget)?;
        let per_page = size / RECORD_SIZE;
        let capacity = product(directory.len(), per_page)?;
        let record = |id: usize| {
            let page = directory.get(id / per_page).ok_or(BAD_RECORD)?;
            range(page, (id % per_page) * RECORD_SIZE, RECORD_SIZE)
        };
        let root = record(0)?;
        if root[66] != 5 || u32le(root, 68)? != FREE || u32le(root, 72)? != FREE {
            return Err(BAD_RECORD);
        }
        let mut mini = mini_sectors(header, root, &mut sectors, budget)?;
        let mut streams = buffer(capacity, budget)?;
        let mut seen = buffer(capacity, budget)?;
        seen.resize(capacity, false);
        let mut pending = buffer(capacity, budget)?;
        let mut schedule = |id: u32, stack: &mut Vec<usize>| -> Result<()> {
            if id != FREE {
                let visited = seen.get_mut(id as usize).ok_or(BAD_RECORD)?;
                if id == 0 || *visited {
                    return Err(BAD_RECORD);
                }
                *visited = true;
                stack.push(id as usize);
            }
            Ok(())
        };

        // Mark entries when scheduling, so two sibling pointers cannot enqueue
        // the same record. Even a completely unbalanced directory uses no recursion.
        schedule(u32le(root, 76)?, &mut pending)?;
        while let Some(id) = pending.pop() {
            budget.charge(RECORD_SIZE)?;
            let entry = record(id)?;
            schedule(u32le(entry, 68)?, &mut pending)?;
            schedule(u32le(entry, 72)?, &mut pending)?;
            match entry[66] {
                1 => continue, // A storage object. Do not follow its child link.
                2 if u32le(entry, 76)? == FREE => (),
                _ => return Err(BAD_RECORD),
            }
            let name = Name::read(entry)?;
            let length = length(entry, size, data.len())?;
            let first = u32le(entry, 116)?;
            let pages = if length < CUTOFF {
                chain(&mut mini, first, Some(length.div_ceil(MINI_SIZE)), budget)?
            } else {
                chain(&mut sectors, first, Some(length.div_ceil(size)), budget)?
            };
            streams.push(Stream {
                name,
                length,
                pages,
            });
        }
        if streams.len() > 1 {
            let comparisons = product(streams.len(), streams.len().ilog2() as usize + 1)?;
            budget.charge(product(comparisons, std::mem::size_of::<Name>())?)?;
            streams.sort_unstable_by(|a, b| a.name.cmp(&b.name));
            if streams.windows(2).any(|pair| pair[0].name == pair[1].name) {
                return Err(Error::Malformed("Two root streams have the same name."));
            }
        }
        Ok(Self { streams })
    }

    fn find(&self, name: &str) -> Option<&Stream<'a>> {
        let key = Name::from_units(name.encode_utf16())?;
        let index = self
            .streams
            .binary_search_by(|stream| stream.name.cmp(&key))
            .ok()?;
        self.streams.get(index)
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    pub(crate) fn stream(&self, name: &str, budget: &mut Budget<'_>) -> Result<Vec<u8>> {
        let stream = self
            .find(name)
            .ok_or(Error::Malformed("A required document stream is missing."))?;
        let mut bytes = buffer(stream.length, budget)?;
        for page in &stream.pages {
            let count = page.len().min(stream.length - bytes.len());
            budget.charge(count)?;
            bytes.extend_from_slice(range(page, 0, count)?);
        }
        Ok(bytes)
    }
}

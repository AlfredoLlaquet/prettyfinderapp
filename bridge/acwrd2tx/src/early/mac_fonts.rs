//! Only a font explicitly selected for the current text can change a byte's
//! meaning here. See docs/macintosh.md for the examples and Apple references.
use super::{range, u16be, u32be, Budget, Error, Result, Text};

const INVALID: Error = Error::Malformed("The Macintosh font records are inconsistent.");
const SPACE: Error = Error::Limit("There is not enough memory to follow the Macintosh fonts.");

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Font {
    #[default]
    Roman,
    Symbol,
    Dingbats,
}

struct Run {
    start: usize,
    end: usize,
    font: Font,
}

#[derive(Default)]
pub(super) struct Fonts {
    word3: bool,
    symbol: Option<u16>,
    dingbats: Option<u16>,
    // The formatting pages use physical file positions. A fast save can
    // reuse the same bytes more than once with different font selections.
    physical: Vec<Run>,
    overrides: Vec<Font>,
    pub(super) active: Vec<Font>,
    pub(super) uncertain: bool,
}

fn table(bytes: &[u8], field: usize) -> Result<&[u8]> {
    let len = usize::from(u16be(bytes, field + 4)?);
    if len == 0 {
        return Ok(&[]);
    }
    let at = u32be(bytes, field)? as usize;
    if at < 256 {
        return Err(INVALID);
    }
    range(bytes, at, len)
}

// Charge the entire reservation, including capacity that may go unused.
fn reserve<T>(items: &mut Vec<T>, count: usize, budget: &mut Budget<'_>) -> Result<()> {
    budget.allocate(count.checked_mul(std::mem::size_of::<T>()).ok_or(SPACE)?)?;
    items.try_reserve_exact(count).map_err(|_| SPACE)
}

// In three Word 5 documents the two short directories each describe an
// entire sequence of adjacent formatting pages. Check both sequences before
// accepting the extra 256 bytes between the header and the text.
pub(super) fn check_extended_header(
    data: &[u8],
    end: usize,
    budget: &mut Budget<'_>,
) -> Result<()> {
    budget.charge(256)?;
    if data[256..512].iter().any(|&byte| byte != 0) {
        return Err(INVALID);
    }
    let mut minimum = end;
    for (field, count_at) in [(118, 184), (124, 186)] {
        let bins = table(data, field)?;
        let count = usize::from(u16be(data, count_at)?);
        if bins.len() != 10
            || count == 0
            || u32be(bins, 0)? != 512
            || u32be(bins, 4)? as usize != end
        {
            return Err(INVALID);
        }
        let first = usize::from(u16be(bins, 8)?) * 512;
        if first < minimum || (field == 124 && first != minimum) {
            return Err(INVALID);
        }
        minimum = first + 512 * count;
        let mut pos = 512;
        for page in range(data, first, 512 * count)?.chunks_exact(512) {
            budget.charge(512)?;
            let runs = usize::from(page[511]);
            if runs == 0 || runs > 101 || u32be(page, 0)? as usize != pos {
                return Err(INVALID);
            }
            for i in 1..=runs {
                let next = u32be(page, i * 4)? as usize;
                if next <= pos || next > end {
                    return Err(INVALID);
                }
                pos = next;
            }
        }
        if pos != end {
            return Err(INVALID);
        }
    }
    Ok(())
}

impl Fonts {
    pub(super) fn read(bytes: &[u8], budget: &mut Budget<'_>) -> Result<Self> {
        let mut fonts = Self::default();
        match fonts.read_tables(bytes, budget) {
            Ok(()) => Ok(fonts),
            // These optional tables cannot change the text or piece bounds.
            // Discard all partial font information if the directory is invalid.
            Err(Error::Malformed(_)) => Ok(Self {
                uncertain: true,
                ..Self::default()
            }),
            Err(error) => Err(error),
        }
    }

    fn read_tables(&mut self, data: &[u8], budget: &mut Budget<'_>) -> Result<()> {
        self.word3 = u16be(data, 0)? == 0xfe34;
        let base = if self.word3 { 30 } else { 64 };
        if !self.word3 && u16be(data, 2)? == 35 {
            // Word 5 gives a name for each local number. The same number
            // can mean different fonts even in two files of this revision.
            let names = table(data, 194)?;
            if names.is_empty() {
                return Ok(());
            }
            // One bit per possible font number lets us reject conflicting
            // assignments without repeated searches through the name list.
            let mut seen = [0u8; 8192];
            let mut at = 2;
            for _ in 0..u16be(names, 0)? {
                let header = range(names, at, 5)?;
                let len = usize::from(header[4]);
                budget.charge(5 + len)?;
                if u16be(header, 0)? != 0 {
                    return Err(INVALID);
                }
                let name = range(names, at + 5, len)?;
                at += 5 + len;
                let id = u16be(header, 2)?;
                let entry = &mut seen[usize::from(id) / 8];
                let bit = 1 << (id % 8);
                if *entry & bit != 0 {
                    return Err(INVALID);
                }
                *entry |= bit;
                match name {
                    b"Symbol" if self.symbol.is_none() => self.symbol = Some(id),
                    b"Zapf Dingbats" if self.dingbats.is_none() => self.dingbats = Some(id),
                    b"Symbol" | b"Zapf Dingbats" => return Err(INVALID),
                    _ => {}
                }
            }
            if at != names.len() {
                return Err(INVALID);
            }
        } else {
            // Word 3 and 4 list numbers alone. Only use Apple's reserved
            // numbers when they also appear in this document's font list.
            let ids = table(data, base + 12 * 6)?;
            if ids.len() % 2 != 0 {
                return Err(INVALID);
            }
            for id in ids.chunks_exact(2) {
                budget.charge(2)?;
                match id {
                    [0, 23] => self.symbol = Some(23),
                    [0, 13] => self.dingbats = Some(13),
                    _ => {}
                }
            }
        }
        if self.symbol.is_none() && self.dingbats.is_none() {
            return Ok(());
        }
        let bins = table(data, base + 9 * 6)?;
        if bins.is_empty() {
            return Ok(());
        }
        if bins.len() < 10 || (bins.len() - 4) % 6 != 0 {
            return Err(INVALID);
        }
        let extended = !self.word3 && u32be(data, 20)? == 512;
        let count = if extended {
            usize::from(u16be(data, 184)?)
        } else {
            (bins.len() - 4) / 6
        };
        let size = if self.word3 { 128 } else { 512 };
        let mut pos = u32be(bins, 0)? as usize;
        if pos < 256 {
            return Err(INVALID);
        }
        for i in 0..count {
            budget.charge(size)?;
            let number = if extended {
                usize::from(u16be(bins, 8)?) + i
            } else {
                usize::from(u16be(bins, (count + 1) * 4 + i * 2)?)
            };
            let page = range(data, number * size, size)?;
            let runs = usize::from(page[size - 1]);
            let array_end = 4 + runs * 5;
            if number * size < 256
                || array_end >= size
                || runs == 0
                || u32be(page, 0)? as usize != pos
            {
                return Err(INVALID);
            }
            let end = u32be(page, runs * 4)? as usize;
            // The compact directory was already checked page by page.
            let limit = if extended {
                end
            } else {
                u32be(bins, i * 4 + 4)? as usize
            };
            // Word 4 sometimes puts an extra position in the final directory
            // entry. The formatting page and the text must end together.
            let extra = i + 1 == count
                && u16be(data, 2)? == 28
                && u16be(data, 10)? & 0x2000 == 0
                && end == u32be(data, 24)? as usize
                && end.checked_add(1) == Some(limit);
            if limit > data.len() || (end != limit && !extra) {
                return Err(INVALID);
            }
            for run in 0..runs {
                let next = u32be(page, (run + 1) * 4)? as usize;
                let offset = usize::from(page[(runs + 1) * 4 + run]);
                if extra && run + 1 == runs && next == pos && offset == 0 {
                    continue;
                }
                if next <= pos || next > end {
                    return Err(INVALID);
                }
                if offset != 0 {
                    let at = if self.word3 { offset } else { 2 * offset };
                    if at < array_end || at >= size - 1 {
                        return Err(INVALID);
                    }
                    let props = range(&page[..size - 1], at + 1, usize::from(page[at]))?;
                    if props.len() >= 4 && props[1] & 0x10 != 0 {
                        let font = self.font(u16be(props, 2)?);
                        if font != Font::Roman {
                            if self.physical.len() == self.physical.capacity() {
                                let amount = self.physical.len().max(8);
                                reserve(&mut self.physical, amount, budget)?;
                            }
                            self.physical.push(Run {
                                start: pos,
                                end: next,
                                font,
                            });
                        }
                    }
                }
                pos = next;
            }
        }
        Ok(())
    }

    fn font(&self, id: u16) -> Font {
        if self.symbol == Some(id) {
            Font::Symbol
        } else if self.dingbats == Some(id) {
            Font::Dingbats
        } else {
            Font::Roman
        }
    }

    pub(super) fn remember(&mut self, properties: &[u8], budget: &mut Budget<'_>) -> Result<()> {
        if self.symbol.is_none() && self.dingbats.is_none() {
            return Ok(());
        }
        // Only accept complete modifier lists whose effect is established.
        // Never scan an unknown operand for a byte resembling a font opcode.
        let op = if self.word3 { 38 } else { 68 };
        let font = match properties {
            [code, hi, lo] | [24, 0 | 1, code, hi, lo] if *code == op => {
                self.font(u16::from_be_bytes([*hi, *lo]))
            }
            _ => Font::Roman,
        };
        if self.overrides.len() == self.overrides.capacity() {
            let count = self.overrides.len().max(8);
            reserve(&mut self.overrides, count, budget)?;
        }
        self.overrides.push(font);
        Ok(())
    }

    pub(super) fn piece(
        &mut self,
        offset: usize,
        logical: std::ops::Range<usize>,
        length: usize,
        change: u16,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        if self.symbol.is_none() && self.dingbats.is_none() {
            return Ok(());
        }
        let limit = offset + logical.len();
        let first = self.physical.partition_point(|run| run.end <= offset);
        let selected = if change & 0x8000 != 0 {
            self.overrides
                .get(usize::from(change & 0x7fff))
                .copied()
                .unwrap_or_default()
        } else {
            Font::Roman
        };
        if selected == Font::Roman
            && (change != 0 || first == self.physical.len() || self.physical[first].start >= limit)
        {
            return Ok(());
        }
        // No font buffer is needed in a document without active symbols.
        if self.active.is_empty() {
            reserve(&mut self.active, length, budget)?;
            for start in (0..length).step_by(4096) {
                let end = (start + 4096).min(length);
                budget.charge(end - start)?;
                self.active.resize(end, Font::Roman);
            }
        }
        if selected != Font::Roman {
            for block in self.active[logical].chunks_mut(4096) {
                budget.charge(block.len())?;
                block.fill(selected);
            }
        } else {
            for run in self.physical[first..]
                .iter()
                .take_while(|r| r.start < limit)
            {
                let start = logical.start + run.start.max(offset) - offset;
                let end = logical.start + run.end.min(limit) - offset;
                for block in self.active[start..end].chunks_mut(4096) {
                    budget.charge(block.len())?;
                    block.fill(run.font);
                }
            }
        }
        Ok(())
    }
}

pub(super) fn decode(
    text: &mut Text,
    bytes: &[u8],
    fonts: &[Font],
    budget: &mut Budget<'_>,
) -> Result<()> {
    let mut start = 0;
    for (index, (&byte, &font)) in bytes.iter().zip(fonts).enumerate() {
        if index % 4096 == 0 {
            budget.charge((bytes.len() - index).min(4096))?;
        }
        if font == Font::Roman || byte < 32 || byte == 127 {
            continue;
        }
        text.legacy(&bytes[start..index], 10000, budget)?;
        text.mac_glyph(glyph(font, byte), budget)?;
        start = index + 1;
    }
    text.legacy(&bytes[start..], 10000, budget)
}

// Apple Symbol and Zapf Dingbats mappings. Each row begins at a multiple
// of sixteen. Leave private glyphs and the later euro assignment uncertain.
fn glyph(font: Font, byte: u8) -> char {
    let row = match (font, byte >> 4) {
        (Font::Symbol, 2) => " !∀#∃%&∍()∗+,−./",
        (Font::Symbol, 3) => "0123456789:;<=>?",
        (Font::Symbol, 4) => "≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟ",
        (Font::Symbol, 5) => "ΠΘΡΣΤΥςΩΞΨΖ[∴]⊥_",
        (Font::Symbol, 6) => "�αβχδεφγηιϕκλμνο",
        (Font::Symbol, 7) => "πθρστυϖωξψζ{|}∼",
        (Font::Symbol, 10) => "�ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓",
        (Font::Symbol, 11) => "°±″≥×∝∂•÷≠≡≈…⏐⎯↵",
        (Font::Symbol, 12) => "ℵℑℜ℘⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉",
        (Font::Symbol, 13) => "∠∇®©™∏√⋅¬∧∨⇔⇐⇑⇒⇓",
        (Font::Symbol, 14) => "◊〈®©™∑⎛⎜⎝⎡⎢⎣⎧⎨⎩⎪",
        (Font::Symbol, 15) => "�〉∫⌠⎮⌡⎞⎟⎠⎤⎥⎦⎫⎬⎭",
        (Font::Dingbats, 2) => " ✁✂✃✄☎✆✇✈✉☛☞✌✍✎✏",
        (Font::Dingbats, 3) => "✐✑✒✓✔✕✖✗✘✙✚✛✜✝✞✟",
        (Font::Dingbats, 4) => "✠✡✢✣✤✥✦✧★✩✪✫✬✭✮✯",
        (Font::Dingbats, 5) => "✰✱✲✳✴✵✶✷✸✹✺✻✼✽✾✿",
        (Font::Dingbats, 6) => "❀❁❂❃❄❅❆❇❈❉❊❋●❍■❏",
        (Font::Dingbats, 7) => "❐❑❒▲▼◆❖◗❘❙❚❛❜❝❞",
        (Font::Dingbats, 8) => "❨❩❪❫❬❭❮❯❰❱❲❳❴❵",
        (Font::Dingbats, 10) => "�❡❢❣❤❥❦❧♣♦♥♠①②③④",
        (Font::Dingbats, 11) => "⑤⑥⑦⑧⑨⑩❶❷❸❹❺❻❼❽❾❿",
        (Font::Dingbats, 12) => "➀➁➂➃➄➅➆➇➈➉➊➋➌➍➎➏",
        (Font::Dingbats, 13) => "➐➑➒➓➔→↔↕➘➙➚➛➜➝➞➟",
        (Font::Dingbats, 14) => "➠➡➢➣➤➥➦➧➨➩➪➫➬➭➮➯",
        (Font::Dingbats, 15) => "�➱➲➳➴➵➶➷➸➹➺➻➼➽➾",
        _ => "",
    };
    row.chars()
        .nth(usize::from(byte & 15))
        .unwrap_or(char::REPLACEMENT_CHARACTER)
}

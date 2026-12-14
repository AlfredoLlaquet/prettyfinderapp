//! A control character embedded in an instruction can look like the start
//! of another field. Consult the main document's Plcfld (MS-DOC §2.8.25).
use super::*;

/// A fixed array bounds the repair. More discrepancies, contradictory
/// markers, or a broken index all leave the ordinary decoder in charge.
#[derive(Default)]
struct Repair {
    count: usize,
    positions: [usize; 32],
}

impl Pieces<'_> {
    pub(super) fn main_story(
        &mut self,
        limit: usize,
        record: Result<&[u8]>,
        text: &mut Text,
        budget: &mut Budget<'_>,
    ) -> Result<()> {
        let mut start = 0;
        if let Ok(index) = record {
            if let Some(repair) = self.unlisted_starts(limit, index, budget)? {
                text.warn("AcWrd2Tx ignored extra field markers inside instructions after checking the document's field index.");
                for &skip in &repair.positions[..repair.count] {
                    self.emit_range(start, skip, text, budget)?;
                    start = skip + 1;
                }
            }
        }
        self.emit_range(start, limit, text, budget)
    }

    fn unlisted_starts(
        &self,
        limit: usize,
        index: &[u8],
        budget: &mut Budget<'_>,
    ) -> Result<Option<Repair>> {
        // N field records, N+1 positions. The last position is not a marker.
        if index.len() < 16 || (index.len() - 4) % 6 != 0 {
            return Ok(None);
        }
        let count = (index.len() - 4) / 6;
        let (positions, fields) = index.split_at(4 * (count + 1));
        let mut next = 0;
        let mut stack = [false; 64];
        let mut depth = 0;
        let mut repair = Repair::default();
        for piece in 0..self.descriptors.len() / 8 {
            budget.charge(12)?;
            let (start, end, offset, width) = self.location(piece)?;
            if start >= limit {
                break;
            }
            let bytes = range(self.word, offset, (end.min(limit) - start) * width)?;
            for (i, unit) in bytes.chunks_exact(width).enumerate() {
                if i % 4096 == 0 {
                    budget.charge(4096.min(bytes.len() / width - i))?;
                }
                let marker = unit[0];
                if !matches!(marker, 19..=21) || (width == 2 && unit[1] != 0) {
                    continue;
                }
                let pos = start + i;
                if next >= count || u32le(positions, 4 * next)? as usize != pos {
                    // Only an extra opening marker in an indexed instruction
                    // qualifies. Never skip ordinary text or an indexed result.
                    if marker != 19
                        || depth == 0
                        || !stack[depth - 1]
                        || repair.count == repair.positions.len()
                    {
                        return Ok(None);
                    }
                    repair.positions[repair.count] = pos;
                    repair.count += 1;
                    continue;
                }
                if fields[2 * next] & 31 != marker {
                    return Ok(None);
                }
                next += 1;
                match marker {
                    19 if depth < stack.len() => {
                        stack[depth] = true;
                        depth += 1;
                    }
                    20 if depth != 0 && stack[depth - 1] => stack[depth - 1] = false,
                    21 if depth != 0 => depth -= 1,
                    _ => return Ok(None),
                }
            }
        }
        Ok((next == count && depth == 0 && repair.count != 0).then_some(repair))
    }
}

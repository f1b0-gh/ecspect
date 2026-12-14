//! Allocation preflight only; upstream decoding and native admission remain mandatory.
use ecspect_core::Error;
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub max_bytes: usize,
    pub max_nodes: usize,
    pub max_collection: usize,
    pub max_depth: usize,
    pub max_rows: usize,
    pub max_page_bytes: usize,
    pub max_page_values: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_bytes: 32 * 1024 * 1024,
            max_nodes: 4 * 1024 * 1024,
            max_collection: 262145,
            max_depth: 256,
            max_rows: 4096,
            max_page_bytes: 64 * 1024 * 1024,
            max_page_values: 1_048_576,
        }
    }
}
#[derive(Debug, PartialEq, Eq)]
pub struct Footer {
    pub schema_elements: usize,
    pub schema_depth: usize,
    pub row_groups: usize,
    pub rows: usize,
}
#[derive(Debug, PartialEq, Eq)]
pub struct Page {
    pub header_bytes: usize,
    pub compressed_bytes: usize,
    pub uncompressed_bytes: usize,
    pub values: usize,
    pub kind: i32,
    pub encoding: Option<i32>,
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn required(value: Option<i64>, maximum: usize) -> Result<usize, Error> {
    let value = usize::try_from(value.ok_or_else(|| invalid("missing Parquet size/count"))?)
        .map_err(|_| invalid("negative Parquet size/count"))?;
    if value > maximum {
        return Err(invalid("Parquet size/count limit exceeded"));
    }
    Ok(value)
}
impl Limits {
    fn check(self) -> Result<(), Error> {
        let cap = Self::default();
        for (value, maximum) in [
            (self.max_bytes, cap.max_bytes),
            (self.max_nodes, cap.max_nodes),
            (self.max_collection, cap.max_collection),
            (self.max_depth, cap.max_depth),
            (self.max_rows, cap.max_rows),
            (self.max_page_bytes, cap.max_page_bytes),
            (self.max_page_values, cap.max_page_values),
        ] {
            if value == 0 || value > maximum {
                return Err(invalid("invalid Parquet preflight limits"));
            }
        }
        Ok(())
    }
}
struct Scanner<'a> {
    bytes: &'a [u8],
    pos: usize,
    nodes: usize,
    limits: Limits,
}
impl<'a> Scanner<'a> {
    fn new(bytes: &'a [u8], limits: Limits) -> Result<Self, Error> {
        limits.check()?;
        if bytes.len() > limits.max_bytes {
            return Err(invalid("Parquet header byte limit exceeded"));
        }
        Ok(Self {
            bytes,
            pos: 0,
            nodes: 0,
            limits,
        })
    }
    fn touch(&mut self, depth: usize) -> Result<(), Error> {
        if depth > self.limits.max_depth || self.nodes >= self.limits.max_nodes {
            return Err(invalid("Parquet traversal budget exceeded"));
        }
        self.nodes += 1;
        Ok(())
    }
    fn take(&mut self, count: usize) -> Result<&'a [u8], Error> {
        let end = self
            .pos
            .checked_add(count)
            .ok_or_else(|| invalid("Parquet header offset overflow"))?;
        let bytes = self
            .bytes
            .get(self.pos..end)
            .ok_or_else(|| invalid("truncated Parquet compact header"))?;
        self.pos = end;
        Ok(bytes)
    }
    fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }
    fn unsigned(&mut self) -> Result<u64, Error> {
        let mut value = 0_u64;
        for shift in (0..70).step_by(7) {
            let byte = self.byte()?;
            if shift == 63 && byte > 1 {
                return Err(invalid("Parquet varint overflow"));
            }
            value |= u64::from(byte & 127) << shift;
            if byte & 128 == 0 {
                return Ok(value);
            }
        }
        Err(invalid("unterminated Parquet varint"))
    }
    fn signed(&mut self) -> Result<i64, Error> {
        let value = self.unsigned()?;
        Ok((value >> 1) as i64 ^ -((value & 1) as i64))
    }
    fn integer(&mut self, kind: u8, expected: u8, depth: usize) -> Result<i64, Error> {
        self.touch(depth)?;
        if kind != expected {
            return Err(invalid("wrong Parquet integer wire type"));
        }
        let value = self.signed()?;
        if (kind == 4 && i16::try_from(value).is_err())
            || (kind == 5 && i32::try_from(value).is_err())
        {
            return Err(invalid("Parquet signed integer overflow"));
        }
        Ok(value)
    }
    fn count(&mut self) -> Result<usize, Error> {
        let count = self.unsigned()?;
        if count > i32::MAX as u64 || count > self.limits.max_collection as u64 {
            return Err(invalid("Parquet collection limit exceeded"));
        }
        Ok(count as usize)
    }
    fn sequence(&mut self) -> Result<(usize, u8), Error> {
        let header = self.byte()?;
        let count = if header >> 4 == 15 {
            self.count()?
        } else {
            usize::from(header >> 4)
        };
        if count > self.limits.max_collection {
            return Err(invalid("Parquet collection limit exceeded"));
        }
        let kind = header & 15;
        if count != 0 && !(1..=12).contains(&kind) {
            return Err(invalid("invalid Parquet sequence element type"));
        }
        Ok((count, kind))
    }
    fn object<F>(&mut self, depth: usize, mut field: F) -> Result<(), Error>
    where
        F: FnMut(&mut Self, i16, u8, usize) -> Result<(), Error>,
    {
        self.touch(depth)?;
        let mut previous = 0_i16;
        let mut seen = std::collections::BTreeSet::new();
        loop {
            let header = self.byte()?;
            if header == 0 {
                return Ok(());
            }
            let kind = header & 15;
            if !(1..=12).contains(&kind) {
                return Err(invalid("invalid Parquet compact field type"));
            }
            let delta = i16::from(header >> 4);
            let id = if delta == 0 {
                i16::try_from(self.signed()?).map_err(|_| invalid("Parquet field id overflow"))?
            } else {
                previous
                    .checked_add(delta)
                    .ok_or_else(|| invalid("Parquet field delta overflow"))?
            };
            if id <= 0 || !seen.insert(id) {
                return Err(invalid("duplicate or invalid Parquet field id"));
            }
            previous = id;
            field(self, id, kind, depth + 1)?;
        }
    }
    fn skip(&mut self, kind: u8, depth: usize, inline_bool: bool) -> Result<(), Error> {
        if kind == 12 {
            return self.object(depth, |s, _, kind, depth| s.skip(kind, depth, true));
        }
        if (4..=6).contains(&kind) {
            self.integer(kind, kind, depth)?;
            return Ok(());
        }
        self.touch(depth)?;
        match kind {
            1 | 2 => {
                if !inline_bool && !matches!(self.byte()?, 1 | 2) {
                    return Err(invalid("invalid Parquet Boolean"));
                }
            }
            3 => {
                self.take(1)?;
            }
            7 => {
                self.take(8)?;
            }
            8 => {
                let size = usize::try_from(self.unsigned()?)
                    .map_err(|_| invalid("Parquet binary length overflow"))?;
                self.take(size)?;
            }
            9 | 10 => {
                let (count, element) = self.sequence()?;
                for _ in 0..count {
                    self.skip(element, depth + 1, false)?;
                }
            }
            11 => {
                let count = self.count()?;
                if count != 0 {
                    let kinds = self.byte()?;
                    for _ in 0..count {
                        self.skip(kinds >> 4, depth + 1, false)?;
                        self.skip(kinds & 15, depth + 1, false)?;
                    }
                }
            }
            _ => return Err(invalid("unsupported Parquet compact type")),
        }
        Ok(())
    }
    fn schema(&mut self, kind: u8, depth: usize) -> Result<(usize, usize), Error> {
        self.touch(depth)?;
        if kind != 9 {
            return Err(invalid("Parquet schema must be a list"));
        }
        let (count, element) = self.sequence()?;
        if count == 0 || element != 12 {
            return Err(invalid("Parquet schema elements must be structs"));
        }
        let mut remaining: Vec<usize> = Vec::new();
        let mut max_depth = 0;
        for index in 0..count {
            while remaining.last() == Some(&0) {
                remaining.pop();
            }
            if index != 0 {
                let parent = remaining
                    .last_mut()
                    .ok_or_else(|| invalid("extra Parquet schema node"))?;
                *parent -= 1;
            }
            let schema_depth = remaining.len() + 1;
            if schema_depth > self.limits.max_depth {
                return Err(invalid("Parquet logical schema depth exceeded"));
            }
            max_depth = max_depth.max(schema_depth);
            let mut children = None;
            self.object(depth + 1, |s, id, kind, depth| {
                if id == 5 {
                    children = Some(s.integer(kind, 5, depth)?);
                    Ok(())
                } else {
                    s.skip(kind, depth, true)
                }
            })?;
            let children = required(Some(children.unwrap_or(0)), count - index - 1)?;
            if children != 0 {
                remaining.push(children);
            }
        }
        if remaining.iter().any(|n| *n != 0) {
            return Err(invalid("truncated Parquet schema tree"));
        }
        Ok((count, max_depth))
    }
}

/// Scan the exact footer metadata bytes, excluding length/magic trailer.
/// This bounds traversal/allocation declarations; it does not admit a Parquet file.
pub fn footer(bytes: &[u8], limits: Limits) -> Result<Footer, Error> {
    let mut scanner = Scanner::new(bytes, limits)?;
    let (mut schema, mut rows, mut groups) = (None, None, None);
    scanner.object(1, |s, id, kind, depth| {
        match id {
            2 => {
                schema = Some(s.schema(kind, depth)?);
            }
            3 => {
                rows = Some(required(Some(s.integer(kind, 6, depth)?), limits.max_rows)?);
            }
            4 => {
                s.touch(depth)?;
                if kind != 9 {
                    return Err(invalid("Parquet row groups must be a list"));
                }
                let (count, element) = s.sequence()?;
                if count > limits.max_rows || (count != 0 && element != 12) {
                    return Err(invalid("Parquet row-group count or type invalid"));
                }
                groups = Some(count);
                for _ in 0..count {
                    s.skip(element, depth + 1, false)?;
                }
            }
            _ => s.skip(kind, depth, true)?,
        }
        Ok(())
    })?;
    if scanner.pos != bytes.len() {
        return Err(invalid("trailing Parquet footer bytes"));
    }
    let (schema_elements, schema_depth) =
        schema.ok_or_else(|| invalid("missing Parquet schema"))?;
    Ok(Footer {
        schema_elements,
        schema_depth,
        row_groups: groups.ok_or_else(|| invalid("missing Parquet row groups"))?,
        rows: rows.ok_or_else(|| invalid("missing Parquet row count"))?,
    })
}

#[derive(Default)]
struct PagePart {
    integers: [Option<i64>; 7],
}
fn subheader(scanner: &mut Scanner<'_>, kind: u8, depth: usize) -> Result<PagePart, Error> {
    if kind != 12 {
        return Err(invalid("Parquet page subheader must be a struct"));
    }
    let mut part = PagePart::default();
    scanner.object(depth, |s, id, kind, depth| {
        if (1..=6).contains(&id) && kind == 5 {
            part.integers[id as usize] = Some(s.integer(kind, 5, depth)?);
        } else {
            s.skip(kind, depth, true)?;
        }
        Ok(())
    })?;
    Ok(part)
}
/// Scan a bounded prefix containing a complete header. Payload bytes are not decoded.
pub fn page(bytes: &[u8], limits: Limits) -> Result<Page, Error> {
    let mut scanner = Scanner::new(bytes, limits)?;
    let (mut page_type, mut compressed, mut uncompressed) = (None, None, None);
    let mut parts: [Option<PagePart>; 4] = [None, None, None, None];
    scanner.object(1, |s, id, kind, depth| {
        match id {
            1 => page_type = Some(s.integer(kind, 5, depth)?),
            2 => uncompressed = Some(s.integer(kind, 5, depth)?),
            3 => compressed = Some(s.integer(kind, 5, depth)?),
            5..=8 => parts[(id - 5) as usize] = Some(subheader(s, kind, depth)?),
            _ => s.skip(kind, depth, true)?,
        }
        Ok(())
    })?;
    let kind = required(page_type, 3)?;
    let part = parts[kind]
        .as_ref()
        .ok_or_else(|| invalid("missing matching Parquet page subheader"))?;
    if parts
        .iter()
        .enumerate()
        .any(|(index, part)| index != kind && part.is_some())
    {
        return Err(invalid("conflicting Parquet page subheaders"));
    }
    let compressed_bytes = required(compressed, limits.max_page_bytes)?;
    let uncompressed_bytes = required(uncompressed, limits.max_page_bytes)?;
    let values = if kind == 1 {
        0
    } else {
        required(part.integers[1], limits.max_page_values)?
    };
    if kind == 3 {
        let nulls = required(part.integers[2], values)?;
        let rows = required(part.integers[3], limits.max_rows.min(values))?;
        let definitions = required(part.integers[5], uncompressed_bytes)?;
        let repetitions = required(part.integers[6], uncompressed_bytes)?;
        if definitions + repetitions > uncompressed_bytes
            || definitions + repetitions > compressed_bytes
            || nulls > values
            || rows > values
        {
            return Err(invalid("inconsistent Parquet V2 page sizes"));
        }
    }
    Ok(Page {
        header_bytes: scanner.pos,
        compressed_bytes,
        uncompressed_bytes,
        values,
        kind: kind as i32,
        encoding: if kind == 1 {
            None
        } else {
            Some(required(part.integers[if kind == 3 { 4 } else { 2 }], 9)? as i32)
        },
    })
}

//! Typed row cells; the caller must validate the selected native dataset before/after.
use super::{
    layout::{FieldShape, Layout, Node},
    numbers::{NumberKind, NumericCell},
};
use ecspect_core::{
    Error,
    raw_document::{KeyBoundary, Kind, Limits, RawDocument, RawNode},
    validation::{MappingCardinality as Cardinality, MappingRepresentation as Representation},
};
use std::{collections::BTreeMap, io::Write};

#[derive(Clone, Debug)]
pub enum Dynamic {
    Null,
    Bool(bool),
    Text(String),
    Number(NumericCell),
    Array(Vec<Dynamic>),
    Object(Vec<(String, Dynamic)>),
}
#[derive(Clone, Debug)]
pub enum GeoCell {
    Hash(String),
    Coordinates(Vec<NumericCell>),
    LatLon { lat: NumericCell, lon: NumericCell },
    Point(Vec<NumericCell>),
}
#[derive(Clone, Debug)]
pub enum Cell {
    Missing,
    Null,
    Bool(bool),
    Text(String),
    Number(NumericCell),
    Struct(Vec<Cell>),
    List(Vec<Cell>),
    Dictionary(Vec<(String, Dynamic)>),
    Opaque(String),
    DatePair(NumericCell, String),
    Geo(GeoCell),
}
#[derive(Clone, Copy, Debug)]
pub struct RowLimits {
    pub max_cells: usize,
    pub max_depth: usize,
    pub max_bytes: usize,
}
impl Default for RowLimits {
    fn default() -> Self {
        Self {
            max_cells: 65536,
            max_depth: 64,
            max_bytes: 1024 * 1024,
        }
    }
}
pub struct Rows<'a> {
    layout: &'a Layout,
    limits: RowLimits,
}
impl<'a> Rows<'a> {
    pub fn new(layout: &'a Layout, limits: RowLimits) -> Result<Self, Error> {
        let ceiling = RowLimits::default();
        if limits.max_cells == 0
            || limits.max_cells > ceiling.max_cells
            || limits.max_depth > ceiling.max_depth
            || limits.max_bytes == 0
            || limits.max_bytes > ceiling.max_bytes
        {
            return Err(invalid("invalid row resource limits"));
        }
        Ok(Self { layout, limits })
    }
    pub fn encode(&self, document: &RawDocument<'_>) -> Result<Cell, Error> {
        // Count complete compact JSON before cloning any data. A caller can have
        // parsed with looser limits; RawDocument itself is not our resource gate.
        write_raw(
            document.root(),
            0,
            &mut Budget::new(self.limits),
            &mut Output::new(self.limits.max_bytes, false),
        )?;
        encode_node(
            &self.layout.root,
            Some(document.root()),
            0,
            &mut Budget::new(self.limits),
        )
    }
    pub fn decode(&self, cell: &Cell) -> Result<String, Error> {
        let mut output = Output::new(self.limits.max_bytes, true);
        decode_node(
            &self.layout.root,
            cell,
            0,
            &mut Budget::new(self.limits),
            &mut output,
        )?;
        let text = output.finish()?;
        // Bound the full JSON tree, including atoms such as geo/date pairs and
        // opaque payloads whose internal nodes are not separate typed cells.
        RawDocument::parse_with_limits(text.as_bytes(), self.limits.json())?;
        Ok(text)
    }
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
impl RowLimits {
    fn json(self) -> Limits {
        Limits {
            max_bytes: self.max_bytes,
            max_depth: self.max_depth,
            max_nodes: self.max_cells,
        }
    }
}
struct Budget {
    limits: RowLimits,
    cells: usize,
}
impl Budget {
    fn new(limits: RowLimits) -> Self {
        Self { limits, cells: 0 }
    }
    fn touch(&mut self, depth: usize) -> Result<(), Error> {
        if depth > self.limits.max_depth || self.cells >= self.limits.max_cells {
            return Err(invalid("row cell or depth budget exceeded"));
        }
        self.cells += 1;
        Ok(())
    }
}
struct Output {
    bytes: Option<Vec<u8>>,
    written: usize,
    limit: usize,
}
impl Output {
    fn new(limit: usize, retain: bool) -> Self {
        Self {
            bytes: retain.then(Vec::new),
            written: 0,
            limit,
        }
    }
    fn text(&mut self, value: &str) -> Result<(), Error> {
        self.write_all(value.as_bytes())?;
        Ok(())
    }
    fn string(&mut self, value: &str) -> Result<(), Error> {
        serde_json::to_writer(self, value)?;
        Ok(())
    }
    fn number(&mut self, kind: NumberKind, value: &NumericCell) -> Result<(), Error> {
        if value
            .token
            .as_ref()
            .is_some_and(|v| v.len() > self.limit - self.written)
        {
            return Err(invalid("numeric token exceeds remaining row bytes"));
        }
        self.text(&kind.decode(value)?)
    }
    fn finish(self) -> Result<String, Error> {
        String::from_utf8(
            self.bytes
                .ok_or_else(|| invalid("counting output has no buffer"))?,
        )
        .map_err(|_| invalid("invalid encoded UTF-8"))
    }
}
impl Write for Output {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if bytes.len() > self.limit - self.written {
            return Err(std::io::Error::other("row byte budget exceeded"));
        }
        if let Some(output) = &mut self.bytes {
            output.extend_from_slice(bytes);
        }
        self.written += bytes.len();
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn write_raw(
    raw: RawNode<'_>,
    depth: usize,
    budget: &mut Budget,
    out: &mut Output,
) -> Result<(), Error> {
    budget.touch(depth)?;
    match raw.kind() {
        Kind::Null => out.text("null"),
        Kind::Bool => out.text(if raw.boolean() == Some(true) {
            "true"
        } else {
            "false"
        }),
        Kind::String => out.string(raw.string().ok_or_else(|| invalid("string required"))?),
        Kind::Number => out.text(
            raw.number_token()
                .ok_or_else(|| invalid("number required"))?,
        ),
        Kind::Array => {
            out.text("[")?;
            for (i, item) in raw
                .items()
                .ok_or_else(|| invalid("array required"))?
                .enumerate()
            {
                if i > 0 {
                    out.text(",")?;
                }
                write_raw(item, depth + 1, budget, out)?;
            }
            out.text("]")
        }
        Kind::Object => {
            out.text("{")?;
            for (i, (key, value)) in raw
                .members()
                .ok_or_else(|| invalid("object required"))?
                .enumerate()
            {
                if i > 0 {
                    out.text(",")?;
                }
                out.string(key)?;
                out.text(":")?;
                write_raw(value, depth + 1, budget, out)?;
            }
            out.text("}")
        }
    }
}
fn cardinality(node: &Node) -> Cardinality {
    node.field
        .as_ref()
        .map_or(Cardinality::Scalar, |field| field.cardinality)
}
fn representation(node: &Node, value: Representation) -> bool {
    node.field
        .as_ref()
        .is_some_and(|field| field.representations.contains(&value))
}
fn boundary(node: &Node) -> KeyBoundary {
    node.field
        .as_ref()
        .map_or(KeyBoundary::Structural, |field| field.boundary)
}
fn kind(node: &Node) -> &str {
    node.field.as_ref().map_or("object", |field| field.kind)
}
fn is_dictionary(node: &Node) -> bool {
    representation(node, Representation::Dictionary)
}
fn coordinates(raw: RawNode<'_>) -> bool {
    raw.items().is_some_and(|mut values| {
        (2..=3).contains(&values.len()) && values.all(|v| v.kind() == Kind::Number)
    })
}
fn ordinary_array(node: &Node) -> bool {
    cardinality(node) != Cardinality::Scalar
        && !is_dictionary(node)
        && (!representation(node, Representation::DatePair)
            || representation(node, Representation::Native))
}

fn encode_node(
    node: &Node,
    value: Option<RawNode<'_>>,
    depth: usize,
    budget: &mut Budget,
) -> Result<Cell, Error> {
    budget.touch(depth)?;
    let Some(raw) = value else {
        return Ok(Cell::Missing);
    };
    if boundary(node) == KeyBoundary::Opaque {
        if raw.kind() == Kind::Null {
            return Ok(Cell::Null);
        }
        let mut out = Output::new(budget.limits.max_bytes, true);
        write_raw(raw, depth, &mut Budget::new(budget.limits), &mut out)?;
        return Ok(Cell::Opaque(out.finish()?));
    }
    if is_dictionary(node) {
        return encode_scalar(node, raw, depth, budget);
    }
    if representation(node, Representation::DatePair)
        && raw.kind() == Kind::Array
        && let Some(items) = raw.items()
        && items.len() == 2
        && let Some(first) = raw.at(0)
        && first.kind() == Kind::Number
        && let Some(second) = raw.at(1).and_then(RawNode::string)
    {
        return Ok(Cell::DatePair(
            NumberKind::Long.encode(first)?,
            second.to_owned(),
        ));
    }
    if kind(node) == "geo_point" && cardinality(node) != Cardinality::Array && coordinates(raw) {
        return encode_scalar(node, raw, depth, budget);
    }
    if let Some(items) = raw.items() {
        if !ordinary_array(node) {
            return Err(invalid("array is outside the native storage shape"));
        }
        let mut cells = Vec::new();
        for item in items {
            budget.touch(depth + 1)?;
            cells.push(encode_scalar(node, item, depth + 1, budget)?);
        }
        return Ok(Cell::List(cells));
    }
    if cardinality(node) == Cardinality::Array {
        return Err(invalid("native array required"));
    }
    encode_scalar(node, raw, depth, budget)
}
fn encode_scalar(
    node: &Node,
    raw: RawNode<'_>,
    depth: usize,
    budget: &mut Budget,
) -> Result<Cell, Error> {
    match boundary(node) {
        KeyBoundary::Structural => {
            let members = raw
                .members()
                .ok_or_else(|| invalid("structural object required"))?;
            for (key, _) in members {
                if !node.children.contains_key(key) {
                    return Err(invalid("unrepresented structural field"));
                }
            }
            let mut fields = Vec::new();
            for (key, child) in &node.children {
                fields.push(encode_node(child, raw.get(key), depth + 1, budget)?);
            }
            Ok(Cell::Struct(fields))
        }
        KeyBoundary::Dictionary => {
            let mut entries = Vec::new();
            for (key, value) in raw
                .members()
                .ok_or_else(|| invalid("dictionary object required"))?
            {
                let cell = encode_dynamic(value, depth + 1, budget)?;
                if is_dictionary(node) && !keyword_value(&cell) {
                    return Err(invalid("keyword dictionary value required"));
                }
                entries.push((key.to_owned(), cell));
            }
            Ok(Cell::Dictionary(entries))
        }
        KeyBoundary::Opaque => Err(invalid("opaque boundary cannot be a collection element")),
        KeyBoundary::Leaf => match kind(node) {
            "boolean" => Ok(Cell::Bool(
                raw.boolean().ok_or_else(|| invalid("boolean required"))?,
            )),
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" | "ip" => Ok(Cell::Text(
                raw.string()
                    .ok_or_else(|| invalid("string required"))?
                    .to_owned(),
            )),
            "date" => {
                if let Some(text) = raw.string() {
                    if date_text(node.field.as_ref()) {
                        return Ok(Cell::Text(text.to_owned()));
                    }
                    return Err(invalid("epoch_millis requires a number"));
                }
                Ok(Cell::Number(NumberKind::Long.encode(raw)?))
            }
            "geo_point" => Ok(Cell::Geo(encode_geo(raw)?)),
            numeric => Ok(Cell::Number(NumberKind::from_native(numeric)?.encode(raw)?)),
        },
    }
}
fn date_text(field: Option<&FieldShape>) -> bool {
    field.is_some_and(|f| {
        f.representations
            .iter()
            .any(|r| *r != Representation::EpochMillis)
    })
}
fn keyword_value(value: &Dynamic) -> bool {
    matches!(value, Dynamic::Text(_))
        || matches!(value, Dynamic::Array(items) if items.iter().all(|v| matches!(v, Dynamic::Text(_))))
}
fn encode_dynamic(raw: RawNode<'_>, depth: usize, budget: &mut Budget) -> Result<Dynamic, Error> {
    budget.touch(depth)?;
    Ok(match raw.kind() {
        Kind::Null => Dynamic::Null,
        Kind::Bool => Dynamic::Bool(raw.boolean().ok_or_else(|| invalid("boolean required"))?),
        Kind::String => Dynamic::Text(
            raw.string()
                .ok_or_else(|| invalid("string required"))?
                .to_owned(),
        ),
        Kind::Number => Dynamic::Number(NumberKind::Number.encode(raw)?),
        Kind::Array => {
            let mut items = Vec::new();
            for value in raw.items().ok_or_else(|| invalid("array required"))? {
                items.push(encode_dynamic(value, depth + 1, budget)?);
            }
            Dynamic::Array(items)
        }
        Kind::Object => {
            let mut entries = Vec::new();
            for (key, value) in raw.members().ok_or_else(|| invalid("object required"))? {
                entries.push((key.to_owned(), encode_dynamic(value, depth + 1, budget)?));
            }
            Dynamic::Object(entries)
        }
    })
}
fn encode_coordinates(raw: RawNode<'_>) -> Result<Vec<NumericCell>, Error> {
    if !coordinates(raw) {
        return Err(invalid("two or three geo coordinates required"));
    }
    raw.items()
        .ok_or_else(|| invalid("geo coordinates required"))?
        .map(|v| NumberKind::Number.encode(v))
        .collect()
}
fn encode_geo(raw: RawNode<'_>) -> Result<GeoCell, Error> {
    if let Some(text) = raw.string() {
        return Ok(GeoCell::Hash(text.to_owned()));
    }
    if raw.kind() == Kind::Array {
        return Ok(GeoCell::Coordinates(encode_coordinates(raw)?));
    }
    if raw.members().is_none_or(|members| members.count() != 2) {
        return Err(invalid("native geo object required"));
    }
    if let (Some(lat), Some(lon)) = (raw.get("lat"), raw.get("lon")) {
        return Ok(GeoCell::LatLon {
            lat: NumberKind::Number.encode(lat)?,
            lon: NumberKind::Number.encode(lon)?,
        });
    }
    if raw.get("type").and_then(RawNode::string) == Some("Point")
        && let Some(coords) = raw.get("coordinates")
    {
        return Ok(GeoCell::Point(encode_coordinates(coords)?));
    }
    Err(invalid("unsupported geo object"))
}

fn decode_node(
    node: &Node,
    cell: &Cell,
    depth: usize,
    budget: &mut Budget,
    out: &mut Output,
) -> Result<(), Error> {
    budget.touch(depth)?;
    if boundary(node) == KeyBoundary::Opaque {
        return match cell {
            Cell::Null => out.text("null"),
            Cell::Opaque(text) => {
                let document =
                    RawDocument::parse_with_limits(text.as_bytes(), budget.limits.json())?;
                write_raw(document.root(), depth, &mut Budget::new(budget.limits), out)
            }
            _ => Err(invalid("opaque payload cell required")),
        };
    }
    if is_dictionary(node) {
        return decode_scalar(node, cell, depth, budget, out);
    }
    if let Cell::DatePair(number, text) = cell {
        if !representation(node, Representation::DatePair) {
            return Err(invalid("unrepresented date pair"));
        }
        out.text("[")?;
        out.number(NumberKind::Long, number)?;
        out.text(",")?;
        out.string(text)?;
        return out.text("]");
    }
    if let Cell::List(items) = cell {
        if !ordinary_array(node) {
            return Err(invalid("unrepresented array cell"));
        }
        out.text("[")?;
        for (i, item) in items.iter().enumerate() {
            budget.touch(depth + 1)?;
            if i > 0 {
                out.text(",")?;
            }
            decode_scalar(node, item, depth + 1, budget, out)?;
        }
        return out.text("]");
    }
    if cardinality(node) == Cardinality::Array {
        return Err(invalid("array cell required"));
    }
    decode_scalar(node, cell, depth, budget, out)
}
fn decode_scalar(
    node: &Node,
    cell: &Cell,
    depth: usize,
    budget: &mut Budget,
    out: &mut Output,
) -> Result<(), Error> {
    match (boundary(node), cell) {
        (KeyBoundary::Structural, Cell::Struct(fields)) => {
            if fields.len() != node.children.len() {
                return Err(invalid("wrong structural slot count"));
            }
            out.text("{")?;
            let mut first = true;
            for ((key, child), value) in node.children.iter().zip(fields) {
                if matches!(value, Cell::Missing) {
                    budget.touch(depth + 1)?;
                    continue;
                }
                if !first {
                    out.text(",")?;
                }
                first = false;
                out.string(key)?;
                out.text(":")?;
                decode_node(child, value, depth + 1, budget, out)?;
            }
            out.text("}")
        }
        (KeyBoundary::Dictionary, Cell::Dictionary(entries)) => {
            decode_object(entries, is_dictionary(node), depth, budget, out)
        }
        (KeyBoundary::Leaf, Cell::Bool(value)) if kind(node) == "boolean" => {
            out.text(if *value { "true" } else { "false" })
        }
        (KeyBoundary::Leaf, Cell::Text(text))
            if matches!(
                kind(node),
                "keyword"
                    | "constant_keyword"
                    | "wildcard"
                    | "text"
                    | "match_only_text"
                    | "version"
                    | "ip"
            ) || (kind(node) == "date" && date_text(node.field.as_ref())) =>
        {
            out.string(text)
        }
        (KeyBoundary::Leaf, Cell::Number(number)) => {
            let numeric = if kind(node) == "date" {
                NumberKind::Long
            } else {
                NumberKind::from_native(kind(node))?
            };
            out.number(numeric, number)
        }
        (KeyBoundary::Leaf, Cell::Geo(geo)) if kind(node) == "geo_point" => decode_geo(geo, out),
        _ => Err(invalid("cell variant does not match native scalar shape")),
    }
}
fn decode_object(
    entries: &[(String, Dynamic)],
    keyword: bool,
    depth: usize,
    budget: &mut Budget,
    out: &mut Output,
) -> Result<(), Error> {
    if entries.len() > budget.limits.max_cells.saturating_sub(budget.cells) {
        return Err(invalid("dictionary cell budget exceeded"));
    }
    let mut ordered = BTreeMap::new();
    let mut key_bytes = 0_usize;
    for (key, value) in entries {
        key_bytes = key_bytes.saturating_add(key.len());
        if key_bytes > out.limit - out.written {
            return Err(invalid("dictionary key byte budget exceeded"));
        }
        if ordered.insert(key, value).is_some() {
            return Err(invalid("duplicate literal dictionary key"));
        }
    }
    out.text("{")?;
    for (i, (key, value)) in ordered.into_iter().enumerate() {
        if keyword {
            // Charge actual traversal in decode_dynamic below. Check collection
            // sizes first so type checks cannot scan beyond the remaining bound.
            if let Dynamic::Array(items) = value
                && items.len().saturating_add(1)
                    > budget.limits.max_cells.saturating_sub(budget.cells)
            {
                return Err(invalid("keyword dictionary array cell budget exceeded"));
            }
            if !keyword_value(value) {
                return Err(invalid("invalid keyword dictionary cell"));
            }
        }
        if i > 0 {
            out.text(",")?;
        }
        out.string(key)?;
        out.text(":")?;
        decode_dynamic(value, depth + 1, budget, out)?;
    }
    out.text("}")
}
fn decode_dynamic(
    value: &Dynamic,
    depth: usize,
    budget: &mut Budget,
    out: &mut Output,
) -> Result<(), Error> {
    budget.touch(depth)?;
    match value {
        Dynamic::Null => out.text("null"),
        Dynamic::Bool(value) => out.text(if *value { "true" } else { "false" }),
        Dynamic::Text(text) => out.string(text),
        Dynamic::Number(number) => out.number(NumberKind::Number, number),
        Dynamic::Object(entries) => decode_object(entries, false, depth, budget, out),
        Dynamic::Array(items) => {
            out.text("[")?;
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.text(",")?;
                }
                decode_dynamic(item, depth + 1, budget, out)?;
            }
            out.text("]")
        }
    }
}
fn decode_coordinates(values: &[NumericCell], out: &mut Output) -> Result<(), Error> {
    if !(2..=3).contains(&values.len()) {
        return Err(invalid("invalid geo coordinate count"));
    }
    out.text("[")?;
    for (i, value) in values.iter().enumerate() {
        if i > 0 {
            out.text(",")?;
        }
        out.number(NumberKind::Number, value)?;
    }
    out.text("]")
}
fn decode_geo(geo: &GeoCell, out: &mut Output) -> Result<(), Error> {
    match geo {
        GeoCell::Hash(text) => out.string(text),
        GeoCell::Coordinates(values) => decode_coordinates(values, out),
        GeoCell::LatLon { lat, lon } => {
            out.text("{\"lat\":")?;
            out.number(NumberKind::Number, lat)?;
            out.text(",\"lon\":")?;
            out.number(NumberKind::Number, lon)?;
            out.text("}")
        }
        GeoCell::Point(values) => {
            out.text("{\"coordinates\":")?;
            decode_coordinates(values, out)?;
            out.text(",\"type\":\"Point\"}")
        }
    }
}

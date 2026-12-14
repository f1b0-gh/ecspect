//! Native admission boundary shared by the future physical writer and reader.
use super::{
    layout::Layout,
    rows::{Cell, Dynamic, RowLimits, Rows},
};
use crate::descriptor_store::DescriptorRegistry;
use ecspect_core::{
    Error,
    analytics::{DatasetDescriptor, selection::FieldSelection},
    dataset::DatasetPlan,
    raw_document::{Limits, RawDocument},
};

#[derive(Clone, Copy, Debug)]
pub struct BatchLimits {
    pub max_rows: usize,
    pub max_bytes: usize,
    pub max_cells: usize,
    pub row: RowLimits,
}
impl Default for BatchLimits {
    fn default() -> Self {
        Self {
            max_rows: 4096,
            max_bytes: 16 * 1024 * 1024,
            max_cells: 1_048_576,
            row: RowLimits::default(),
        }
    }
}
pub struct PreparedBatch {
    selection: String,
    cells: Vec<Cell>,
}
impl PreparedBatch {
    pub fn selection(&self) -> &str {
        &self.selection
    }
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }
}
pub struct RecordCodec<'a> {
    plan: &'a DatasetPlan,
    layout: Layout,
    descriptor: DatasetDescriptor,
    limits: BatchLimits,
}
impl<'a> RecordCodec<'a> {
    pub fn compile(plan: &'a DatasetPlan, limits: BatchLimits) -> Result<Self, Error> {
        Self::compile_with_selection(plan, None, limits)
    }
    /// Reject present values outside the projection; validate against the full plan.
    pub fn compile_selected(
        plan: &'a DatasetPlan,
        selection: &FieldSelection,
        limits: BatchLimits,
    ) -> Result<Self, Error> {
        Self::compile_with_selection(plan, Some(selection), limits)
    }
    fn compile_with_selection(
        plan: &'a DatasetPlan,
        selection: Option<&FieldSelection>,
        limits: BatchLimits,
    ) -> Result<Self, Error> {
        let ceiling = BatchLimits::default();
        if limits.max_rows == 0
            || limits.max_rows > ceiling.max_rows
            || limits.max_bytes == 0
            || limits.max_bytes > ceiling.max_bytes
            || limits.max_cells == 0
            || limits.max_cells > ceiling.max_cells
        {
            return Err(invalid("invalid native batch limits"));
        }
        let shape = plan.mapping_shape()?;
        let layout = match selection {
            Some(selection) => Layout::compile_selected(&shape, selection)?,
            None => Layout::compile(&shape)?,
        };
        Rows::new(&layout, limits.row)?;
        let descriptor = DatasetDescriptor::from_dataset(plan)?;
        Ok(Self {
            plan,
            layout,
            descriptor,
            limits,
        })
    }
    pub fn layout(&self) -> &Layout {
        &self.layout
    }
    pub fn descriptor(&self) -> &DatasetDescriptor {
        &self.descriptor
    }
    pub fn prepare(&self, selection: &str, documents: &[&[u8]]) -> Result<PreparedBatch, Error> {
        self.selection(selection)?;
        self.row_count(documents.len())?;
        let mut input_bytes = 0_usize;
        for document in documents {
            input_bytes = input_bytes
                .checked_add(document.len())
                .ok_or_else(|| invalid("batch byte budget overflow"))?;
            if input_bytes > self.limits.max_bytes {
                return Err(invalid("native batch byte budget exceeded"));
            }
        }
        let mut cells = Vec::new();
        let mut used = 0;
        for (index, bytes) in documents.iter().enumerate() {
            let (limits, retained) = self.remaining(used, 0)?;
            let document = RawDocument::parse_with_limits(
                bytes,
                Limits {
                    max_nodes: limits.max_cells,
                    max_depth: limits.max_depth,
                    max_bytes: limits.max_bytes,
                },
            )?;
            self.admit(selection, &document, index)?;
            let cell = Rows::new(&self.layout, limits)?.encode(&document)?;
            used += count(&cell, retained)?;
            cells.push(cell);
        }
        Ok(PreparedBatch {
            selection: selection.to_owned(),
            cells,
        })
    }
    pub fn restore(
        &self,
        registry: &DescriptorRegistry,
        reference: &str,
        selection: &str,
        cells: &[Cell],
    ) -> Result<Vec<String>, Error> {
        self.selection(selection)?;
        self.row_count(cells.len())?;
        registry.read(reference, &self.descriptor)?;
        let mut documents = Vec::new();
        let (mut used, mut bytes) = (0, 0);
        for (index, cell) in cells.iter().enumerate() {
            let (limits, retained) = self.remaining(used, bytes)?;
            used += count(cell, retained)?;
            let text = Rows::new(&self.layout, limits)?.decode(cell)?;
            let document = RawDocument::parse_with_limits(
                text.as_bytes(),
                Limits {
                    max_nodes: limits.max_cells,
                    max_depth: limits.max_depth,
                    max_bytes: limits.max_bytes,
                },
            )?;
            self.admit(selection, &document, index)?;
            bytes += text.len();
            documents.push(text);
        }
        Ok(documents)
    }
    fn selection(&self, selection: &str) -> Result<(), Error> {
        if self.plan.base_plan(selection).is_none() {
            return Err(invalid("unknown native dataset selection"));
        }
        Ok(())
    }
    fn row_count(&self, rows: usize) -> Result<(), Error> {
        if rows > self.limits.max_rows {
            return Err(invalid("native batch row budget exceeded"));
        }
        Ok(())
    }
    fn remaining(&self, used: usize, bytes: usize) -> Result<(RowLimits, RowLimits), Error> {
        let cells = self.limits.max_cells.saturating_sub(used);
        let bytes = self.limits.max_bytes.saturating_sub(bytes);
        if cells == 0 || bytes == 0 {
            return Err(invalid("native batch cell or byte budget exhausted"));
        }
        let row = RowLimits {
            max_cells: self.limits.row.max_cells,
            max_bytes: self.limits.row.max_bytes.min(bytes),
            max_depth: self.limits.row.max_depth,
        };
        // Raw JSON nodes inside an opaque value do not allocate retained typed
        // cells. Keep the row parser's node limit independent of batch capacity.
        // Preparing may temporarily allocate one bounded row before this charge.
        let retained = RowLimits {
            max_cells: row.max_cells.min(cells),
            ..row
        };
        Ok((row, retained))
    }
    fn admit(
        &self,
        selection: &str,
        document: &RawDocument<'_>,
        index: usize,
    ) -> Result<(), Error> {
        let report = self.plan.validate(selection, document)?;
        if let Some(first) = report.diagnostics.first() {
            return Err(Error::Invalid(format!(
                "batch row {index}: {} at {}: {}",
                first.diagnostic.code, first.diagnostic.path, first.diagnostic.message
            )));
        }
        Ok(())
    }
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

// Count retained typed nodes, including Missing slots: small source objects can
// otherwise expand across many schema fields in every row of a bounded batch.
fn count(cell: &Cell, limits: RowLimits) -> Result<usize, Error> {
    let mut usage = Usage { limits, nodes: 0 };
    usage.cell(cell, 0)?;
    Ok(usage.nodes)
}
struct Usage {
    limits: RowLimits,
    nodes: usize,
}
impl Usage {
    fn enter(&mut self, depth: usize) -> Result<(), Error> {
        if self.nodes >= self.limits.max_cells || depth > self.limits.max_depth {
            return Err(invalid("native batch cell or depth budget exceeded"));
        }
        self.nodes += 1;
        Ok(())
    }
    fn cell(&mut self, cell: &Cell, depth: usize) -> Result<(), Error> {
        self.enter(depth)?;
        match cell {
            Cell::Struct(fields) | Cell::List(fields) => {
                for field in fields {
                    self.cell(field, depth + 1)?;
                }
            }
            Cell::Dictionary(entries) => {
                for (_, value) in entries {
                    self.dynamic(value, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn dynamic(&mut self, value: &Dynamic, depth: usize) -> Result<(), Error> {
        self.enter(depth)?;
        match value {
            Dynamic::Array(values) => {
                for value in values {
                    self.dynamic(value, depth + 1)?;
                }
            }
            Dynamic::Object(entries) => {
                for (_, value) in entries {
                    self.dynamic(value, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

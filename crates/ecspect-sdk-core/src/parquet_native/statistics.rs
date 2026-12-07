//! Bounded row-group statistics for nonrepeated admitted physical leaves.
use arrow_array::{ArrayRef, RecordBatch, StringArray, StructArray};
use arrow_schema::{DataType, Fields};
use parquet::{
    file::properties::{EnabledStatistics, WriterPropertiesBuilder},
    schema::types::ColumnPath,
};

const MAX_TEXT_STATISTIC_BYTES: usize = 64;

pub(super) fn configure(
    builder: WriterPropertiesBuilder,
    batch: &RecordBatch,
) -> WriterPropertiesBuilder {
    visit(
        builder
            .set_statistics_enabled(EnabledStatistics::None)
            .set_statistics_truncate_length(Some(MAX_TEXT_STATISTIC_BYTES)),
        batch.schema().fields(),
        batch.columns(),
        &[],
    )
}
fn visit(
    mut builder: WriterPropertiesBuilder,
    fields: &Fields,
    columns: &[ArrayRef],
    prefix: &[String],
) -> WriterPropertiesBuilder {
    for (field, column) in fields.iter().zip(columns) {
        let mut path = prefix.to_vec();
        path.push(field.name().clone());
        let enabled = match field.data_type() {
            DataType::Struct(children) => {
                if let Some(values) = column.as_any().downcast_ref::<StructArray>() {
                    builder = visit(builder, children, values.columns(), &path);
                }
                false
            }
            DataType::Boolean | DataType::Int32 | DataType::Int64 => true,
            // Parquet's requested truncation length is not a hard upper bound:
            // unincrementable UTF-8 prefixes retain the full upper value.
            // Omit statistics for the whole column if any value is too long.
            DataType::Utf8 => column
                .as_any()
                .downcast_ref::<StringArray>()
                .is_some_and(|values| {
                    values
                        .iter()
                        .flatten()
                        .all(|value| value.len() <= MAX_TEXT_STATISTIC_BYTES)
                }),
            // Repeated values, floats and decimals require separate qualification.
            _ => false,
        };
        if enabled {
            builder = builder
                .set_column_statistics_enabled(ColumnPath::from(path), EnabledStatistics::Chunk);
        }
    }
    builder
}

# Number of source events aggregated into this record, as reported by the source.
# Not a count of assets/observations; no time window or completeness is inferred.
# Absent is not one. Zero is preserved. Exact numeric domain is 0..i64::MAX.
{ "event.ecspect.aggregation.count" = { cardinality = "scalar", minimum = 0 } }

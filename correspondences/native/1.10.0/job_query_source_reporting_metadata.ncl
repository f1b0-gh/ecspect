let base = (import "upgrade-source.ncl") (import "../job_query_source_reporting_metadata.ncl") in
let previous = base.fresh_records in
std.record.remove "fresh_records" base & {
  fresh_records = std.record.remove "records" previous & {
    records = { reporting_metadata = "with_original_syslog_facility" },
  },
}

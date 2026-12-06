let base = (import "upgrade-source.ncl") (import "../process_activity_reported_process_identity.ncl") in
let original = base.fresh_records in
let old_records = original.records in
std.record.remove "fresh_records" base & {
  fresh_records = std.record.remove "records" original & {
    records = old_records & {
      container_projection.privileged = true,
      direct_parent.container_projection.privileged = true,
    },
  },
}

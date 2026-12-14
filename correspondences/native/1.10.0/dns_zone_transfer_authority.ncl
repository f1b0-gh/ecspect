let base = (import "dns-zone-route.ncl") "authority" [] [] in
let ordinary = std.array.at 0 (import "dns_supplementary_records.ncl").record_groups in
let section = std.record.remove "meaning" (std.record.remove "parent" (std.record.remove "partitions" ordinary)) in
base & {record_groups = [section & {
  partitions = [{event_reference = "event.ecspect.dns.authority_refs", source_path = "authority", tag = "authority"}],
  meaning = "Allocate each reported DNS authority record in source order, preserving equal entries as distinct occurrences. Keep its RDATA, owner, class, TTL and RR type together. This array is separate from the transferred zone records and Additional section.",
}]}

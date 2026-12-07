let seed = import "http_activity_span_status_code.ncl" in
let parent = (import "reported-span-parent-uid.ncl") seed in
let duration = (import "reported-span-duration.ncl") seed in
(std.record.remove "id" (std.record.remove "rules" parent)) & {id = "ocsf.http_activity.reported_span_metadata", rules = std.array.map (fun rule => rule & {preserve_unmatched_targets = true}) (parent.rules @ duration.rules)}

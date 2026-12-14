let times = (import "reported-trace-times.ncl") (import "http_activity_span_time.ncl") in
let metadata = (import "reported-trace-metadata.ncl") times in
(import "reported-trace-owned-anchor.ncl") metadata

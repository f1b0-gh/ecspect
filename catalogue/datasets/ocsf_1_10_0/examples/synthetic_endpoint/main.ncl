let prior = import "../../../examples/synthetic_endpoint/main.ncl" in
let release = import "../../../../release/ocsf_1_10_0.ncl" in
std.record.remove "catalogue_version" prior & {catalogue_version = release.version}

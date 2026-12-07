# Keep the routes, source class and rules. Reprepare every target on the new pin.
let target = import "../../../reference/ocsf/1.10.0.provenance.ncl" in
let previous_source = std.contract.from_predicate (fun source =>
  source.version == "1.9.0" &&
  source.nickel_sha256 == "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"
) in
fun decl =>
  let old | previous_source = decl.source in
  std.record.remove "source" decl & {
    source = {
      version = target.version,
      nickel_sha256 = target.nickel_sha256,
      class = old.class,
      class_uid = old.class_uid,
    },
  }

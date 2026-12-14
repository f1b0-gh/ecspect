# Keep the reported remediation scan anchored separately from malware_scan_info.
let scan = import "catalogue/scan-body/security-control.ncl" in
let role = "proactive_scan" in
{
  schema = fun body =>
    let pool = body.fields."entity.target" in
    let new_pool = (std.record.remove "variant" pool) & {
      variant = (std.record.remove "cases" pool.variant) & {
        cases = pool.variant.cases & {"%{role}" = pool.variant.cases.security_control_scan},
      },
    } in
    (std.record.remove "fields" body) & {
      fields = (std.record.remove "entity.target" body.fields) & {
        "entity.target" = new_pool,
        "ecspect.target.scan" = {
          cardinality = "scalar",
          fields = {
            native_ref = {cardinality = "scalar", required = true},
            trigger_type = scan.fields."ecspect.target.scan.trigger_type",
            trigger_type_label = scan.fields."ecspect.target.scan.trigger_type_label",
            trigger_type_unmapped_code = scan.fields."ecspect.target.scan.trigger_type_unmapped_code",
          },
          one_of = [["trigger_type"], ["trigger_type_unmapped_code"]],
          dependent_values = [{field = "trigger_type_unmapped_code", equals = 99,
            any_of = [["trigger_type_label"]]}],
        },
      },
      record_references.remediation_proactive_scan = {
        source = {root = "ecspect.target.scan", descend = [{field = "native_ref"}]},
        target = {root = "entity.target", variant = role},
      },
    },
  role_authority = fun definition =>
    (std.record.remove "fields" definition) & {
      fields = std.array.map (fun field =>
        if field.path == "entity.target.ecspect.context.role" then
          (std.record.remove "allowed_values" field) & {
            allowed_values = field.allowed_values @ [role],
          }
        else field
      ) definition.fields,
    },
  trigger_authority = fun definition =>
    (std.record.remove "fields" definition) & {fields = definition.fields @ [{
      path = "ecspect.target.scan.native_ref",
      type = "keyword",
      description = "Reference to the exact proactive scan entity reported for this remediation activity.",
    }]},
}

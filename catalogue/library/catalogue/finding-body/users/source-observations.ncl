let reported = import "reported-user-layout.ncl" in
reported.extend_owner (
# Exact shared complete source-user owner; Finding retains its complete selection.
let complete_process_native = import "../../../process-source-complete.ncl" in
let membership = import "../group-membership-layout.ncl" in
let manager_membership = import "../manager-membership-layout.ncl" in
let owner = complete_process_native.source_user_owner & {"fields"={"event.ecspect.user_source_observation"={"fields"={"user"={"fields"={"directory"={"fields"={"location"={"fields"={"city_name"={"cardinality"="scalar"},"continent_name"={"cardinality"="scalar"},"country_iso_code"={"cardinality"="scalar"},"postal_code"={"cardinality"="scalar"},"region_iso_code"={"cardinality"="scalar"},"point"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"geohash"={"cardinality"="scalar"}},"not_together"=[["point","partial_coordinates"]]}}}}}}}}} in
let path = "event.ecspect.user_source_observation" in
let root = std.record.get path owner.fields in
let old_variant = root.variant in
let old_cases = old_variant.cases in
(std.record.remove "fields" (std.record.remove "record_references" owner)) & {
  fields = (std.record.remove path owner.fields) & {"%{path}" =
    (std.record.remove "variant" root) & {variant =
      (std.record.remove "cases" old_variant) & {cases =
        std.record.map (fun context prior =>
          if context == "finding_assignee" || context == "related_manager"
          then prior & membership.owner_case
          else membership.other_owner_case prior
        ) old_cases
      }
    }
  },
  record_references = owner.record_references & {
    source_user_finding_assignee_member_groups = membership.reference,
    source_user_related_manager_member_groups = manager_membership.reference,
  },
}
)

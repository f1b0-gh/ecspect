let prior = import "reported-iam-capability-csv.ncl" in
let owner = "event.ecspect.access_analysis.accessors" in
let path = "access_analysis_result.accessors" in
let row = {
  field = path,
  target = owner,
  predicate = {
    encoding = "reported_accessor",
    binding = "observed_identifiers",
    owner = "same_single_access_analysis_of_event",
    identity = "reported_uid_or_name",
    ordering = "source_order",
    duplicates = "preserved_as_separate_accessors",
    empty_collection = "materialize_empty_when_target_absent",
    partial_object = true,
  },
} in
let member = fun source => fun native_member => fun encoding => {
  field = "%{path}[].%{source}",
  target = "%{owner}.%{native_member}",
  predicate = row.predicate & {
    member_encoding = encoding,
  },
} in
(std.record.remove "rows" prior) & {
  rows = prior.rows @ [
    row,
    member "uid" "uid_ref" "related_user_exact_text",
    member "uid_alt" "alternate_uid_ref" "related_user_exact_text",
    member "uid_numeric" "numeric_uid_ref" "related_user_exact_signed_decimal_with_uid",
    member "name" "name_ref" "related_user_exact_text",
    member "full_name" "full_name_ref" "related_user_exact_text",
    member "email_addr" "email_ref" "related_user_email",
    member "has_mfa" "mfa_device_assigned" "boolean",
    member "phone_number" "phone_number" "exact_text",
    member "forward_addr" "forward_address" "email",
  ],
}

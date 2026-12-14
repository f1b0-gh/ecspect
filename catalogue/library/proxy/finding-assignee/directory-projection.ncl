# LDAP fields already declared by the native source-user observation.
let scalar = fun member => fun leaf => {source = member, target = leaf, encoding = "text"} in
let time = fun prefix => {
  source_field = "%{prefix}_time",
  source_datetime_field = "%{prefix}_time_dt",
  target_millis = "%{prefix}_time_millis",
  target_datetime = "%{prefix}_time_dt",
} in
let text_refs = fun member => fun leaf => fun ordered => {
  source = member,
  target = "user.%{leaf}",
  carrier = "related.user",
  binding = "source_process_user_observed_identifiers_%{leaf}",
  source_array = ordered,
} in
{
  directory = {
    source = "ldap_person",
    target = "user.directory",
    source_object = "ldap_person",
    array = false,
    fields = std.array.map (fun member => scalar member member) [
      "cost_center", "department", "given_name", "job_title", "office_location", "phone_number", "surname",
    ] @ [scalar "ldap_cn" "common_name", {source = "labels", target = "labels", encoding = "text_array"}],
    timestamps = std.array.map time ["created", "deleted", "hire", "last_login", "leave", "modified"],
    children = [{
      source = "tags",
      target = "tags",
      source_object = "key_value_object",
      array = true,
      fields = [
        scalar "name" "key",
        scalar "value" "value",
        {source = "values", target = "values", encoding = "text_array"},
      ],
      children = [],
    }],
  },
  owner_references = [
    text_refs "display_name" "directory_display_name_ref" false,
    text_refs "employee_uid" "directory_employee_uid_ref" false,
    text_refs "ldap_dn" "directory_distinguished_name_ref" false,
    text_refs "email_addrs" "directory_email_refs" true,
  ],
  remaining = ["location", "manager"],
}

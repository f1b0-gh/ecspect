let ecspect_shared_0 = {"selectors"={"ecspect.identity.layout"={"absent"=true}},"target_field"="id"} in
let ecspect_shared_1 = {"selectors"={"ecspect.identity.type_layout"={"absent"=true}},"target_field"="entity.sub_type","selection"="untagged_field"} in
let ecspect_shared_2 = {"selectors"={"ecspect.identity.display_layout"={"absent"=true}},"target_field"="entity.display_name"} in
let ecspect_shared_3 = {"selectors"={"ecspect.identity.risk_layout"={"absent"=true}},"target_field"="risk.static_level"} in
let tables = # Exact source-role case tables. Original target predicates stay on companion rules.
# Absence selects only independently qualified source roles; it creates no producer fact.
{
  "directory_display_name" = [
    ecspect_shared_2,
    {
      "selectors" = {
        "ecspect.identity.display_layout" = [
          "directory",
          "directory_account",
        ],
      },
      "target_field" = "entity.display_name",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.display_layout" = [
          "reported_directory",
          "reported_directory_account",
        ],
      },
      "target_field" = "entity.display_name",
      "index" = 1,
    },
  ],
  "directory_distinguished_name" = [
    ecspect_shared_0,
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "distinguished",
          "distinguished_account",
          "distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "alternate_distinguished",
          "alternate_distinguished_account",
          "alternate_distinguished_account_numeric",
          "employee_distinguished",
          "employee_distinguished_account",
          "employee_distinguished_account_numeric",
          "producer_distinguished",
          "producer_distinguished_account",
          "producer_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 1,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "alternate_employee_distinguished",
          "alternate_employee_distinguished_account",
          "alternate_employee_distinguished_account_numeric",
          "producer_alternate_distinguished",
          "producer_alternate_distinguished_account",
          "producer_alternate_distinguished_account_numeric",
          "producer_employee_distinguished",
          "producer_employee_distinguished_account",
          "producer_employee_distinguished_account_numeric",
          "producer_numeric_distinguished",
          "producer_numeric_distinguished_account",
          "producer_numeric_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 2,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate_employee_distinguished",
          "producer_alternate_employee_distinguished_account",
          "producer_alternate_employee_distinguished_account_numeric",
          "producer_alternate_numeric_distinguished",
          "producer_alternate_numeric_distinguished_account",
          "producer_alternate_numeric_distinguished_account_numeric",
          "producer_numeric_employee_distinguished",
          "producer_numeric_employee_distinguished_account",
          "producer_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 3,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate_numeric_employee_distinguished",
          "producer_alternate_numeric_employee_distinguished_account",
          "producer_alternate_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 4,
    },
  ],
  "directory_employee_uid" = [
    ecspect_shared_0,
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "employee",
          "employee_account",
          "employee_account_numeric",
          "employee_distinguished",
          "employee_distinguished_account",
          "employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "alternate_employee",
          "alternate_employee_account",
          "alternate_employee_account_numeric",
          "alternate_employee_distinguished",
          "alternate_employee_distinguished_account",
          "alternate_employee_distinguished_account_numeric",
          "producer_employee",
          "producer_employee_account",
          "producer_employee_account_numeric",
          "producer_employee_distinguished",
          "producer_employee_distinguished_account",
          "producer_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 1,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate_employee",
          "producer_alternate_employee_account",
          "producer_alternate_employee_account_numeric",
          "producer_alternate_employee_distinguished",
          "producer_alternate_employee_distinguished_account",
          "producer_alternate_employee_distinguished_account_numeric",
          "producer_numeric_employee",
          "producer_numeric_employee_account",
          "producer_numeric_employee_account_numeric",
          "producer_numeric_employee_distinguished",
          "producer_numeric_employee_distinguished_account",
          "producer_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 2,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate_numeric_employee",
          "producer_alternate_numeric_employee_account",
          "producer_alternate_numeric_employee_account_numeric",
          "producer_alternate_numeric_employee_distinguished",
          "producer_alternate_numeric_employee_distinguished_account",
          "producer_alternate_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 3,
    },
  ],
  "user_alternate_uid" = [
    ecspect_shared_0,
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "alternate",
          "alternate_account",
          "alternate_account_numeric",
          "alternate_distinguished",
          "alternate_distinguished_account",
          "alternate_distinguished_account_numeric",
          "alternate_employee",
          "alternate_employee_account",
          "alternate_employee_account_numeric",
          "alternate_employee_distinguished",
          "alternate_employee_distinguished_account",
          "alternate_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate",
          "producer_alternate_account",
          "producer_alternate_account_numeric",
          "producer_alternate_distinguished",
          "producer_alternate_distinguished_account",
          "producer_alternate_distinguished_account_numeric",
          "producer_alternate_employee",
          "producer_alternate_employee_account",
          "producer_alternate_employee_account_numeric",
          "producer_alternate_employee_distinguished",
          "producer_alternate_employee_distinguished_account",
          "producer_alternate_employee_distinguished_account_numeric",
          "producer_alternate_numeric",
          "producer_alternate_numeric_account",
          "producer_alternate_numeric_account_numeric",
          "producer_alternate_numeric_distinguished",
          "producer_alternate_numeric_distinguished_account",
          "producer_alternate_numeric_distinguished_account_numeric",
          "producer_alternate_numeric_employee",
          "producer_alternate_numeric_employee_account",
          "producer_alternate_numeric_employee_account_numeric",
          "producer_alternate_numeric_employee_distinguished",
          "producer_alternate_numeric_employee_distinguished_account",
          "producer_alternate_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 1,
    },
  ],
  "user_display_name" = [
    ecspect_shared_2,
    {
      "selectors" = {
        "ecspect.identity.display_layout" = [
          "reported",
          "reported_directory",
          "reported_account",
          "reported_directory_account",
        ],
      },
      "target_field" = "entity.display_name",
      "index" = 0,
    },
  ],
  "user_primary_email" = [
    {
      "selectors" = {
        "ecspect.identity.email_layout" = {
          "absent" = true,
        },
      },
      "target_field" = "email",
    },
    {
      "selectors" = {
        "ecspect.identity.email_layout" = [
          "primary",
          "primary_additional",
        ],
      },
      "target_field" = "email",
      "index" = 0,
    },
  ],
  "user_name" = [
    {
      "selectors" = {
        "ecspect.identity.name_layout" = {
          "absent" = true,
        },
      },
      "target_field" = "name",
    },
    {
      "selectors" = {
        "ecspect.identity.name_layout" = [
          "reported_account",
        ],
      },
      "target_field" = "name",
      "index" = 0,
    },
  ],
  "user_numeric_uid" = [
    ecspect_shared_0,
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_numeric",
          "producer_numeric_account",
          "producer_numeric_account_numeric",
          "producer_numeric_distinguished",
          "producer_numeric_distinguished_account",
          "producer_numeric_distinguished_account_numeric",
          "producer_numeric_employee",
          "producer_numeric_employee_account",
          "producer_numeric_employee_account_numeric",
          "producer_numeric_employee_distinguished",
          "producer_numeric_employee_distinguished_account",
          "producer_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 1,
    },
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer_alternate_numeric",
          "producer_alternate_numeric_account",
          "producer_alternate_numeric_account_numeric",
          "producer_alternate_numeric_distinguished",
          "producer_alternate_numeric_distinguished_account",
          "producer_alternate_numeric_distinguished_account_numeric",
          "producer_alternate_numeric_employee",
          "producer_alternate_numeric_employee_account",
          "producer_alternate_numeric_employee_account_numeric",
          "producer_alternate_numeric_employee_distinguished",
          "producer_alternate_numeric_employee_distinguished_account",
          "producer_alternate_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 2,
    },
  ],
  "risk_label" = [
    ecspect_shared_3,
    {
      "selectors" = {
        "ecspect.identity.risk_layout" = [
          "label",
        ],
      },
      "target_field" = "risk.static_level",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.risk_layout" = [
          "level_label",
        ],
      },
      "target_field" = "risk.static_level",
      "index" = 1,
    },
  ],
  "risk_level" = [
    ecspect_shared_3,
    {
      "selectors" = {
        "ecspect.identity.risk_layout" = [
          "level",
          "level_label",
        ],
      },
      "target_field" = "risk.static_level",
      "index" = 0,
    },
  ],
  "type_kind" = [
    ecspect_shared_1,
    {
      "selectors" = {
        "ecspect.identity.type_layout" = [
          "kind",
          "kind_label",
        ],
      },
      "target_field" = "entity.sub_type",
      "index" = 0,
    },
  ],
  "type_label" = [
    ecspect_shared_1,
    {
      "selectors" = {
        "ecspect.identity.type_layout" = [
          "label",
        ],
      },
      "target_field" = "entity.sub_type",
      "index" = 0,
    },
    {
      "selectors" = {
        "ecspect.identity.type_layout" = [
          "kind_label",
        ],
      },
      "target_field" = "entity.sub_type",
      "index" = 1,
    },
  ],
  "user_uid" = [
    ecspect_shared_0,
    {
      "selectors" = {
        "ecspect.identity.layout" = [
          "producer",
          "producer_account",
          "producer_account_numeric",
          "producer_alternate",
          "producer_alternate_account",
          "producer_alternate_account_numeric",
          "producer_alternate_distinguished",
          "producer_alternate_distinguished_account",
          "producer_alternate_distinguished_account_numeric",
          "producer_alternate_employee",
          "producer_alternate_employee_account",
          "producer_alternate_employee_account_numeric",
          "producer_alternate_employee_distinguished",
          "producer_alternate_employee_distinguished_account",
          "producer_alternate_employee_distinguished_account_numeric",
          "producer_alternate_numeric",
          "producer_alternate_numeric_account",
          "producer_alternate_numeric_account_numeric",
          "producer_alternate_numeric_distinguished",
          "producer_alternate_numeric_distinguished_account",
          "producer_alternate_numeric_distinguished_account_numeric",
          "producer_alternate_numeric_employee",
          "producer_alternate_numeric_employee_account",
          "producer_alternate_numeric_employee_account_numeric",
          "producer_alternate_numeric_employee_distinguished",
          "producer_alternate_numeric_employee_distinguished_account",
          "producer_alternate_numeric_employee_distinguished_account_numeric",
          "producer_distinguished",
          "producer_distinguished_account",
          "producer_distinguished_account_numeric",
          "producer_employee",
          "producer_employee_account",
          "producer_employee_account_numeric",
          "producer_employee_distinguished",
          "producer_employee_distinguished_account",
          "producer_employee_distinguished_account_numeric",
          "producer_numeric",
          "producer_numeric_account",
          "producer_numeric_account_numeric",
          "producer_numeric_distinguished",
          "producer_numeric_distinguished_account",
          "producer_numeric_distinguished_account_numeric",
          "producer_numeric_employee",
          "producer_numeric_employee_account",
          "producer_numeric_employee_account_numeric",
          "producer_numeric_employee_distinguished",
          "producer_numeric_employee_distinguished_account",
          "producer_numeric_employee_distinguished_account_numeric",
        ],
      },
      "target_field" = "id",
      "index" = 0,
    },
  ],
}

in
tables & (
# Companions for explicitly qualified rich-user references. Keep original predicates.
let slots = tables in
let c = import "composition.ncl" in
let clean = fun endpoint => if std.record.has_field "predicates" endpoint
  then std.record.remove "predicates" endpoint else endpoint in
let routes = [
  {suffix = "native_user_uid_ref", table = "user_uid"},
  {suffix = "native_user_alternate_uid_ref", table = "user_alternate_uid"},
  {suffix = "native_user_numeric_uid_ref", table = "user_numeric_uid"},
  {suffix = "native_user_name_ref", table = "user_name"},
  {suffix = "native_user_email_ref", table = "user_primary_email"},
  {suffix = "native_user_display_name_ref", table = "user_display_name"},
  {suffix = "native_user_type_kind_ref", table = "type_kind"},
  {suffix = "native_user_type_label_ref", table = "type_label"},
  {suffix = "native_user_risk_level_ref", table = "risk_level"},
  {suffix = "native_user_risk_label_ref", table = "risk_label"},
  {suffix = "directory_employee_uid_ref", table = "directory_employee_uid"},
  {suffix = "directory_distinguished_name_ref", table = "directory_distinguished_name"},
  {suffix = "directory_display_name_ref", table = "directory_display_name"},
] in
{
  extend = fun body prefixes =>
    let added_selections = c.fields (std.record.from_array (std.array.map (fun prefix => {
      field = prefix,
      value = std.record.from_array (std.array.map (fun route =>
        let name = "%{prefix}_%{route.suffix}" in
        let rule = std.record.get name body.record_references in {
          field = "%{name}_selection",
          value = {
            source = rule.source,
            target = clean rule.target & (if std.record.has_field "alternatives" rule.target then {
              alternatives | force = std.array.map clean rule.target.alternatives,
            } else {}),
            within = {
              kind = "source_ancestor_selection",
              field = rule.within.field,
              depth = rule.within.depth,
              cases = std.record.get route.table slots,
            },
          },
        }) routes),
    }) prefixes)) in
    (std.record.remove "record_references" body) & {
      record_references = c.fields {original = body.record_references, selections = added_selections},
    },
}

)

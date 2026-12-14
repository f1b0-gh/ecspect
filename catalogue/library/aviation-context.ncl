# Independent native context, shared by ADS-B and Remote ID observations.
# Reuse existing user/endpoint relations; operator is not an owner.
let base = (import "../records/unclassified/main.ncl").schema in
let scalar = {cardinality = "scalar"} in
let required = scalar & {required = true} in
let user_tree = base.record_trees.source_user_occurrences in
let operator_source = {root = "event.ecspect.aviation", descend = [{field = "operator_ref"}]} in
let aircraft_ref = fun leaf endpoint => {
  source = {root = "event.ecspect.aviation", descend = [{field = "aircraft"}, {field = leaf}]},
  target = endpoint & {value_type = "string"},
} in
base & {
  fields = {
    # A known aircraft activity does not require an artificial normalization gap.
    "ecspect.normalization.unmapped".required | force = false,
    "event.kind" = required & {allowed_values = ["event"]},
    "entity.name" = scalar & {min_length = 1},
    "device".fields.serial_number = scalar & {min_length = 1},
    "entity.raw.uid" = scalar & {raw_type = "keyword", min_length = 1},
    "entity.raw.uid_alt" = scalar & {raw_type = "keyword", min_length = 1},
    "event.ecspect.aviation" = required & {fields = {
      aircraft = required & {
        any_of = [["name_ref"], ["serial_number_ref"], ["uid_ref"], ["alternate_uid_ref"]],
        fields = {name_ref = scalar, serial_number_ref = scalar, uid_ref = scalar, alternate_uid_ref = scalar},
      },
      operator_ref = required,
      destination_endpoint_ref = scalar,
    }},
    "event.ecspect.user_source_observation" = {
      variant.cases.aircraft_operator = {},
    },
  },
  record_references = {
    aviation_aircraft_name = aircraft_ref "name_ref" {root = "entity.name"},
    aviation_aircraft_serial = aircraft_ref "serial_number_ref" {root = "device", descend = [{field = "serial_number"}]},
    aviation_aircraft_uid = aircraft_ref "uid_ref" {root = "entity.raw.uid"},
    aviation_aircraft_alternate_uid = aircraft_ref "alternate_uid_ref" {root = "entity.raw.uid_alt"},
    aviation_operator = {
      source = operator_source,
      target = {root = "event.ecspect.user_source_observation", variant = "aircraft_operator"},
      within = {kind = "target_reference", field = "parent_ref"},
    },
    aviation_destination = {
      source = {root = "event.ecspect.aviation", descend = [{field = "destination_endpoint_ref"}]},
      target = {root = "ecspect.target.endpoint_observation", variant = "destination"},
    },
  },
  record_trees.source_user_occurrences = {
    nodes.variant.cases | force = user_tree.nodes.variant.cases @ ["aircraft_operator"],
    roots | force = user_tree.roots @ [{source = operator_source}],
  },
}

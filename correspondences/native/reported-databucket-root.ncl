let activity_donor = import "datastore_activity_count.ncl" in
let inventory_donor = import "cloud_resources_inventory_info_count_cloud_resource_inventory.ncl" in
let finding_donor = import "data_security_finding_count.ncl" in
let file = (import "file_query_primary_file.ncl").fresh_records.records in
let classification = std.array.first (import "email_activity_classifications.ncl").anchored_record_groups in
let local_field = std.string.replace "email.ecspect.classification." "" in
let classification_child = {
  source_collection = "data_classifications",
  source_record = "data_classification",
  target_collection = "ecspect.classification",
  source_singleton = {
    field = "data_classification",
    reference = {
      binding = "entity_classification_source_single_ref",
      field = "ecspect.classification_sources.single_ref",
    },
  },
  collection_reference = {
    binding = "entity_classification_source_list_refs",
    field = "ecspect.classification_sources.list_refs",
  },
  fields = classification.fields,
  integers = classification.integers,
  enumerations = std.array.map (fun member => {
    source = member.source_field,
    source_label = member.source_label_field,
    target = local_field member.target_path,
    target_label = local_field member.target_label_path,
    target_unmapped = local_field member.target_unmapped_path,
    known_values = member.known_values,
    require_other_label = member.require_other_label,
  }) classification.enumerations,
} in
let project = fun donor => {
  format_version = donor.format_version,
  id = "ocsf.%{donor.source.class}.reported_databucket",
  source = donor.source,
  routes = donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_databucket",
    meaning = "Construct the reported Databucket as a distinct native resource. Preserve identity, type, addresses, tags, encryption, and the reported file on its owning bucket. Construct typed classification children with separate origins for the singleton and list. Report unconverted members by occurrence path.",
    records = {
      source_path = ["databucket"],
      source_object = "databucket",
      target_collection = "entity.target",
      scope = ["ecspect.context.role", "databucket"],
      databucket_type = true,
      databucket_addresses = true,
      nested_source_root = "encryption_details",
      nested_source_target = "ecspect.encryption",
      presence_constants = [{source = "type_id", target = "ecspect.resource.source_kind", value = "databucket"}],
      fields = [
        {source = "name", target = "name"},
        {source = "uid_alt", target = "raw.uid_alt"},
        {source = "criticality", target = "ecspect.resource.criticality_label"},
        {source = "data", target = "ecspect.resource.data_json", source_encoding = {kind = "json_value", max_bytes = 65536}},
        {source = "encryption_details.key_uid", target = "ecspect.encryption.key_uid"},
        {source = "encryption_details.type", target = "ecspect.encryption.encryption_type"},
      ],
      integers = [{
        source = "encryption_details.key_length",
        target = "ecspect.encryption.key_length",
        decimal = {target = "ecspect.encryption.key_length_decimal", max_bytes = 128},
      }],
      enumerations = [{
        source = "encryption_details.algorithm_id",
        source_label = "encryption_details.algorithm",
        target = "ecspect.encryption.algorithm",
        target_label = "ecspect.encryption.algorithm_label",
        target_unmapped = "ecspect.encryption.unmapped_algorithm_code",
        label_policy = "preserve_reported",
        known_values = [
          {source_id = 1, target_value = "des"},
          {source_id = 2, target_value = "triple_des"},
          {source_id = 3, target_value = "aes"},
          {source_id = 4, target_value = "rsa"},
          {source_id = 5, target_value = "ecc"},
          {source_id = 6, target_value = "sm2"},
        ],
      }],
      identity = {kind = "separate", target = "id", numeric_target = "raw.uid_numeric"},
      inline_children = [classification_child] @ [{"source_collection"="group","source_record"="group","target_collection"="ecspect.resource.group","fields"=[{"source"="desc","target"="desc"},{"source"="domain","target"="domain"},{"source"="name","target"="name"},{"source"="privileges","target"="privileges","source_encoding"={"kind"="text_array"}},{"source"="type","target"="type"},{"source"="uid","target"="uid"},{"source"="uid_alt","target"="uid_alt"}],"scalar"=true,"integers"=[{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="groups","source_record"="group","target_collection"="ecspect.resource.groups","fields"=[{"source"="desc","target"="desc"},{"source"="domain","target"="domain"},{"source"="name","target"="name"},{"source"="privileges","target"="privileges","source_encoding"={"kind"="text_array"}},{"source"="type","target"="type"},{"source"="uid","target"="uid"},{"source"="uid_alt","target"="uid_alt"}],"integers"=[{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="owner","source_record"="user","target_collection"="ecspect.resource.owner","fields"=[{"source"="credential_uid","target"="credential_uid"},{"source"="display_name","target"="display_name"},{"source"="domain","target"="domain"},{"source"="email_addr","target"="email_addr"},{"source"="forward_addr","target"="forward_addr"},{"source"="full_name","target"="full_name"},{"source"="name","target"="name"},{"source"="phone_number","target"="phone_number"},{"source"="risk_level","target"="risk_level"},{"source"="type","target"="type"},{"source"="uid","target"="uid"},{"source"="uid_alt","target"="uid_alt"}],"scalar"=true,"children"=[{"source_collection"="account","source_record"="account","target_collection"="account","fields"=[{"source"="labels","target"="labels","source_encoding"={"kind"="text_array"}},{"source"="name","target"="name"},{"source"="type","target"="type"},{"source"="uid","target"="uid"}],"scalar"=true,"booleans"=[{"source"="is_disabled","target"="is_disabled"},{"source"="is_locked","target"="is_locked"},{"source"="is_on_premises_sync_enabled","target"="is_on_premises_sync_enabled"}],"children"=[{"source_collection"="tags","source_record"="key_value_object","target_collection"="tags","fields"=[{"source"="name","target"="name"},{"source"="value","target"="value"},{"source"="values","target"="values","source_encoding"={"kind"="text_array"}}]}],"integers"=[{"source"="type_id","target"="type_id","enum_codes"=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,99]},{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="groups","source_record"="group","target_collection"="groups","fields"=[{"source"="desc","target"="desc"},{"source"="domain","target"="domain"},{"source"="name","target"="name"},{"source"="privileges","target"="privileges","source_encoding"={"kind"="text_array"}},{"source"="type","target"="type"},{"source"="uid","target"="uid"},{"source"="uid_alt","target"="uid_alt"}],"integers"=[{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="org","source_record"="organization","target_collection"="org","fields"=[{"source"="name","target"="name"},{"source"="ou_name","target"="ou_name"},{"source"="ou_uid","target"="ou_uid"},{"source"="uid","target"="uid"}],"scalar"=true,"integers"=[{"source"="uid_numeric","target"="uid_numeric"}]}],"booleans"=[{"source"="has_mfa","target"="has_mfa"}],"integers"=[{"source"="risk_level_id","target"="risk_level_id","enum_codes"=[0,1,2,3,4,99]},{"source"="risk_score","target"="risk_score","decimal"={"target"="risk_score_decimal","max_bytes"=32766}},{"source"="type_id","target"="type_id","enum_codes"=[0,1,2,3,4,99]},{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="resource_relationship","source_record"="graph","target_collection"="ecspect.resource.reported_resource_relationship","fields"=[{"source"="desc","target"="desc"},{"source"="name","target"="name"},{"source"="query_language","target"="reported_query_language"},{"source"="type","target"="type"},{"source"="uid","target"="uid"}],"scalar"=true,"children"=[{"source_collection"="edges","source_record"="edge","target_collection"="edges","fields"=[{"source"="data","target"="reported_data_json","source_encoding"={"kind"="json_value","max_bytes"=65536}},{"source"="name","target"="name"},{"source"="relation","target"="relation"},{"source"="source","target"="source"},{"source"="target","target"="target"},{"source"="uid","target"="uid"}],"booleans"=[{"source"="is_directed","target"="is_directed"}],"integers"=[{"source"="uid_numeric","target"="uid_numeric"}]},{"source_collection"="nodes","source_record"="node","target_collection"="nodes","fields"=[{"source"="data","target"="reported_data_json","source_encoding"={"kind"="json_value","max_bytes"=65536}},{"source"="desc","target"="desc"},{"source"="name","target"="name"},{"source"="type","target"="type"},{"source"="uid","target"="uid"}]}],"booleans"=[{"source"="is_directed","target"="is_directed"}],"integers"=[{"source"="query_language_id","target"="query_language_id","enum_codes"=[0,1,2,3,4,5,6,7,99]},{"source"="uid_numeric","target"="uid_numeric"}]}],
      inline_text_records = {
        source = "tags",
        target = "ecspect.resource.tags",
        fields = [
          {source = "name", target = "key"},
          {source = "value", target = "value"},
          {source = "values", target = "values", source_encoding = {kind = "text_array"}},
        ],
      },
      linked_records = [{
        source = "file",
        source_record = "file",
        target_collection = "file",
        scope = ["ecspect.context.role", "related_file"],
        binding = "resource_source_entity_databucket_file",
        inline_reference = {
          source = "entity.target.ecspect.resource.file_ref",
          select_named_target = true,
        },
        fields = file.fields,
        enumerations = file.enumerations,
      }],
      root_reference = {
        binding = "event_resource_databucket_ref",
        field = "ecspect.target.resource_context.databucket_ref",
        select_alternative = true,
      },
    },
  },
} in
{activity = project activity_donor, inventory = project inventory_donor, finding = project finding_donor}

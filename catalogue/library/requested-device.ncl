let ecspect_shared_0 = {"cardinality"="scalar","min_length"=0,"lexical"="ocsf_datetime"} in
let ecspect_shared_1 = {"fields"={"current_native_ref"={"cardinality"="scalar","min_length"=1,"required"=true}}} in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=0,"lexical"="integer_decimal"} in
let location_component = import "requested-location.ncl" in
let groups_component = import "requested-device/groups.ncl" in
let organization_component = import "requested-device/organization.ncl" in
let agents_component = import "requested-device/agents.ncl" in
let container_component = import "requested-device/container.ncl" in
let c = import "composition.ncl" in
let hardware_component = import "requested-device/hardware.ncl" in
let interfaces_component = import "requested-device/network-interfaces.ncl" in
let peripherals_component = import "requested-device/peripheral-devices.ncl" in
# Requested-device carrier, OS/image and hardware/interface/peripheral children; requested placement uses its named location component.
let text = {"cardinality" = "scalar", "min_length" = 0} in
let scalar = {"cardinality" = "scalar"} in
let reference = {"cardinality" = "scalar", "min_length" = 1} in
let signed64 = {"cardinality" = "scalar", "minimum" = -9223372036854775808, "maximum" = 9223372036854775807} in
let integer = ecspect_shared_2 in
let tag = {
  "cardinality" = "array",
  "fields" = {
    "name" = {
      "cardinality" = "scalar",
      "min_length" = 0,
      "required" = true
    },
    "value" = text,
    "values" = {
      "cardinality" = "array",
      "min_length" = 0
    }
  },
  "any_of" = [["value"], ["values"]]
} in
let os_body = {
  "cardinality" = "scalar",
  "fields" = {
    "desired_name" = text,
    "desired_version" = text,
    "desired_kernel" = text,
    "type_label" = text,
    "build" = text,
    "edition" = text,
    "cpe_name" = text,
    "country" = text,
    "language" = text,
    "service_pack" = text,
    "name_ref" = reference,
    "version_ref" = reference,
    "kernel_ref" = reference,
    "family_ref" = reference,
    "address_bits" = signed64,
    "service_pack_version" = signed64,
    "address_bits_decimal" = integer,
    "service_pack_version_decimal" = integer,
    "desired_family" = {
      "cardinality" = "scalar",
      "min_length" = 0,
      "allowed_values" = ["windows", "windows_mobile", "linux", "android", "macos", "ios", "ipados", "solaris", "aix", "hp_ux"]
    },
    "unmapped_type_code" = {
      "cardinality" = "scalar",
      "allowed_values" = [0, 99]
    },
    "specialization" = {
      "cardinality" = "scalar",
      "min_length" = 0,
      "allowed_values" = ["windows_mobile", "ipados", "solaris", "aix", "hp_ux"]
    }
  },
  "one_of" = [["desired_name"], ["name_ref"]],
  "any_of" = [["desired_family"], ["family_ref"], ["unmapped_type_code"]],
  "not_together" = [["desired_family", "family_ref"], ["desired_family", "unmapped_type_code"], ["family_ref", "unmapped_type_code"], ["desired_version", "version_ref"], ["desired_kernel", "kernel_ref"], ["address_bits", "address_bits_decimal"], ["service_pack_version", "service_pack_version_decimal"], ["specialization", "unmapped_type_code"], ["specialization", "desired_family"]],
  "dependent_any_of" = {
    "specialization" = [["family_ref"]]
  },
  "dependent_values" = [{
    "field" = "unmapped_type_code",
    "equals" = 99,
    "any_of" = [["type_label"]]
  }],
  "variant" = {
    "field" = "specialization",
    "required" = false,
    "untagged" = {

    },
    "cases" = {
      "windows_mobile" = {

      },
      "ipados" = {

      },
      "solaris" = {

      },
      "aix" = {

      },
      "hp_ux" = {

      }
    }
  }
} in
let image_body = {
  "cardinality" = "scalar",
  "fields" = {
    "desired_identifier" = text,
    "desired_name" = text,
    "tag" = text,
    "desired_tag" = text,
    "desired_path" = text,
    "numeric_identifier" = signed64,
    "labels" = {
      "cardinality" = "array",
      "min_length" = 0
    },
    "desired_labels" = {
      "cardinality" = "array",
      "min_length" = 0
    },
    "file_ref" = reference,
    "path_ref" = reference,
    "native_ref" = reference,
    "uid_ref" = reference,
    "name_ref" = reference,
    "numeric_uid_ref" = reference
  },
  "one_of" = [["uid_ref"], ["desired_identifier"]],
  "not_together" = [["name_ref", "desired_name"], ["tag", "desired_tag"], ["labels", "desired_labels"], ["tags", "desired_tags"], ["desired_path", "file_ref"], ["desired_path", "path_ref"], ["numeric_uid_ref", "numeric_identifier"]],
  "dependent_any_of" = {
    "file_ref" = [["path_ref"]],
    "path_ref" = [["file_ref"]],
    "numeric_identifier" = [["desired_identifier"]],
    "uid_ref" = [["native_ref"]],
    "name_ref" = [["native_ref"]],
    "numeric_uid_ref" = [["native_ref", "uid_ref"]]
  }
} in
let device = {
"cardinality" = "scalar",
"fields" = {
"owner_user_ref" = reference,
"group_refs" = {"cardinality" = "array", "min_length" = 1},
"pool_ref" = reference,
"autoscale_configuration_id" = text,
"description" = text,
"hypervisor" = text,
"subnet_mask" = {
"cardinality" = "scalar",
"min_length" = 0,
"max_length" = 42
},
"virtual_subnet_id" = text,
"virtual_private_cloud_id" = text,
"network_zone" = text,
"boot_time_millis" = signed64,
"boot_time_dt" = ecspect_shared_0,
"created_time_millis" = signed64,
"created_time_dt" = ecspect_shared_0,
"first_seen_time_millis" = signed64,
"first_seen_time_dt" = ecspect_shared_0,
"modified_time_millis" = signed64,
"modified_time_dt" = ecspect_shared_0,
"is_backed_up" = scalar,
"desired_is_backed_up" = scalar,
"is_compliant" = scalar,
"desired_is_compliant" = scalar,
"is_mobile_account_active" = scalar,
"desired_is_mobile_account_active" = scalar,
"is_personal" = scalar,
"desired_is_personal" = scalar,
"is_shared" = scalar,
"desired_is_shared" = scalar,
"is_supervised" = scalar,
"desired_is_supervised" = scalar,
"is_trusted" = scalar,
"desired_is_trusted" = scalar,
"current_native_scope" = scalar,
"current_native_ref" = reference,
"boot_uid_ref" = reference,
"namespace_pid_ref" = reference,
"managed_ref" = scalar,
"last_seen_time_ref" = scalar,
"last_seen_time_dt_ref" = scalar,
"risk_static_level_ref" = reference,
"risk_calculated_level_ref" = reference,
"risk_static_label_ref" = reference,
"risk_calculated_label_ref" = reference,
"risk_static_score_ref" = reference,
"risk_calculated_score_ref" = reference,
"risk_static_score_norm_ref" = reference,
"risk_calculated_score_norm_ref" = reference,
"device_ref" = reference,
"eid_device_ref" = reference,
"iccid_device_ref" = reference,
"vendor_organization_ref" = reference,
"model_ref" = reference,
"model_identifier_ref" = reference,
"vendor_name_ref" = reference,
"vendor_organization_name_ref" = reference,
"eid_ref" = reference,
"iccid_ref" = reference,
"uid_ref" = scalar,
"alternate_uid_ref" = scalar,
"numeric_uid_ref" = scalar,
"os_machine_uuid_ref" = scalar,
"hostname_ref" = scalar,
"name_ref" = scalar,
"domain_ref" = scalar,
"imei_ref" = scalar,
"imei_refs" = {
"cardinality" = "array"
},
"meid_ref" = scalar,
"udid_ref" = scalar,
"type_ref" = scalar,
"type_label_ref" = scalar,
"ip_ref" = scalar,
"mac_ref" = scalar,
"scoped_ip_ref" = reference,
"nic_organization_ref" = scalar,
"nic_vendor_ref" = scalar,
"vlan_ref" = scalar,
"region_ref" = scalar,
"namespace_process_ref" = reference,
"cloud_ref" = reference,
"interface_ref" = reference,
"instance_uid_ref" = reference,
"interface_uid_ref" = reference,
"interface_name_ref" = reference,
"ipv6_zone_id" = {
"cardinality" = "scalar",
"min_length" = 1,
"max_length" = 37
},
"desired_uid" = text,
"related_uid_ref" = reference,
"desired_uid_alt" = text,
"related_uid_alt_ref" = reference,
"desired_name" = text,
"related_name_ref" = reference,
"desired_hostname" = text,
"related_hostname_ref" = reference,
"desired_instance_uid" = text,
"related_instance_uid_ref" = reference,
"desired_interface_uid" = text,
"desired_interface_name" = text,
"desired_domain" = text,
"desired_imei" = text,
"related_imei_ref" = reference,
"desired_imei_list" = {
"cardinality" = "array",
"min_length" = 0
},
"related_imei_refs" = {
"cardinality" = "array",
"min_length" = 1
},
"desired_meid" = text,
"related_meid_ref" = reference,
"desired_udid" = text,
"related_udid_ref" = reference,
"desired_os_machine_uuid" = {
"cardinality" = "scalar",
"min_length" = 0,
"lexical" = "uuid"
},
"related_os_machine_uuid_ref" = reference,
"desired_ip" = {
"cardinality" = "scalar",
"min_length" = 0,
"max_length" = 40,
"lexical" = "ocsf_ip"
},
"related_ip_ref" = reference,
"desired_is_managed" = scalar,
"desired_model" = text,
"desired_vendor_name" = text,
"desired_eid" = text,
"desired_iccid" = text,
"desired_mac_vendor" = text,
"desired_region" = text,
"desired_vlan_uid" = text,
"desired_uid_numeric" = signed64,
"desired_type" = scalar,
"desired_type_label" = text,
"unmapped_type_code" = {
"cardinality" = "scalar",
"allowed_values" = [0, 99]
},
"desired_risk_label" = text,
"desired_risk_level" = scalar,
"unmapped_risk_code" = {
"cardinality" = "scalar",
"allowed_values" = [99]
},
"desired_risk_score" = signed64,
"desired_risk_score_decimal" = ecspect_shared_2,
"desired_mac" = {
"cardinality" = "scalar",
"min_length" = 0,
"max_length" = 32,
"lexical" = "ocsf_mac"
}
},
"any_of" = [["desired_ip"], ["ip_ref"], ["related_ip_ref"], ["scoped_ip_ref"], ["desired_uid"], ["uid_ref"], ["related_uid_ref"], ["desired_name"], ["name_ref"], ["related_name_ref"], ["desired_hostname"], ["hostname_ref"], ["related_hostname_ref"], ["desired_instance_uid"], ["instance_uid_ref"], ["related_instance_uid_ref"], ["desired_interface_uid"], ["interface_uid_ref"], ["desired_interface_name"], ["interface_name_ref"]],
"one_of" = [["desired_type"], ["type_ref"], ["unmapped_type_code"]],
"dependent_any_of" = {
"boot_uid_ref" = [["current_native_ref", "current_native_scope"]],
"managed_ref" = [["current_native_ref", "current_native_scope"]],
"last_seen_time_ref" = [["current_native_ref", "current_native_scope"]],
"last_seen_time_dt_ref" = [["current_native_ref", "current_native_scope"]],
"risk_static_level_ref" = [["current_native_ref", "current_native_scope"]],
"risk_calculated_level_ref" = [["current_native_ref", "current_native_scope"]],
"risk_static_label_ref" = [["current_native_ref", "current_native_scope"]],
"risk_calculated_label_ref" = [["current_native_ref", "current_native_scope"]],
"risk_static_score_ref" = [["current_native_ref", "current_native_scope"]],
"risk_calculated_score_ref" = [["current_native_ref", "current_native_scope"]],
"risk_static_score_norm_ref" = [["current_native_ref", "current_native_scope"]],
"risk_calculated_score_norm_ref" = [["current_native_ref", "current_native_scope"]],
"uid_ref" = [["current_native_ref", "current_native_scope"]],
"alternate_uid_ref" = [["current_native_ref", "current_native_scope"]],
"numeric_uid_ref" = [["uid_ref"], ["desired_uid"], ["related_uid_ref"]],
"os_machine_uuid_ref" = [["current_native_ref", "current_native_scope"]],
"hostname_ref" = [["current_native_ref", "current_native_scope"]],
"name_ref" = [["current_native_ref", "current_native_scope"]],
"domain_ref" = [["current_native_ref", "current_native_scope"]],
"imei_ref" = [["current_native_ref", "current_native_scope"]],
"imei_refs" = [["current_native_ref", "current_native_scope"]],
"meid_ref" = [["current_native_ref", "current_native_scope"]],
"udid_ref" = [["current_native_ref", "current_native_scope"]],
"type_ref" = [["current_native_ref", "current_native_scope"]],
"type_label_ref" = [["current_native_ref", "current_native_scope"]],
"ip_ref" = [["current_native_ref", "current_native_scope"]],
"mac_ref" = [["current_native_ref", "current_native_scope"]],
"scoped_ip_ref" = [["ipv6_zone_id", "current_native_ref", "current_native_scope"]],
"instance_uid_ref" = [["cloud_ref"]],
"interface_uid_ref" = [["interface_ref"]],
"interface_name_ref" = [["interface_ref"]],
"namespace_pid_ref" = [["namespace_process_ref"]],
"namespace_process_ref" = [["namespace_pid_ref"]],
"model_ref" = [["device_ref"]],
"model_identifier_ref" = [["device_ref"]],
"vendor_name_ref" = [["device_ref"]],
"vendor_organization_name_ref" = [["vendor_organization_ref"]],
"eid_ref" = [["eid_device_ref"]],
"iccid_ref" = [["iccid_device_ref"]],
"region_ref" = [["cloud_ref"]],
"nic_vendor_ref" = [["nic_organization_ref"]],
"ipv6_zone_id" = [["scoped_ip_ref"]],
"desired_uid_numeric" = [["desired_uid"], ["uid_ref"], ["related_uid_ref"]]
},
"not_together" = [["is_backed_up", "desired_is_backed_up"], ["is_compliant", "desired_is_compliant"], ["is_mobile_account_active", "desired_is_mobile_account_active"], ["is_personal", "desired_is_personal"], ["is_shared", "desired_is_shared"], ["is_supervised", "desired_is_supervised"], ["is_trusted", "desired_is_trusted"], ["desired_uid", "uid_ref"], ["desired_uid", "related_uid_ref"], ["uid_ref", "related_uid_ref"], ["desired_uid_alt", "alternate_uid_ref"], ["desired_uid_alt", "related_uid_alt_ref"], ["alternate_uid_ref", "related_uid_alt_ref"], ["desired_name", "name_ref"], ["desired_name", "related_name_ref"], ["name_ref", "related_name_ref"], ["desired_hostname", "hostname_ref"], ["desired_hostname", "related_hostname_ref"], ["hostname_ref", "related_hostname_ref"], ["desired_instance_uid", "instance_uid_ref"], ["desired_instance_uid", "related_instance_uid_ref"], ["instance_uid_ref", "related_instance_uid_ref"], ["desired_interface_uid", "interface_uid_ref"], ["desired_interface_name", "interface_name_ref"], ["desired_domain", "domain_ref"], ["desired_imei", "imei_ref"], ["desired_imei", "related_imei_ref"], ["imei_ref", "related_imei_ref"], ["desired_imei_list", "imei_refs"], ["desired_imei_list", "related_imei_refs"], ["imei_refs", "related_imei_refs"], ["desired_meid", "meid_ref"], ["desired_meid", "related_meid_ref"], ["meid_ref", "related_meid_ref"], ["desired_udid", "udid_ref"], ["desired_udid", "related_udid_ref"], ["udid_ref", "related_udid_ref"], ["desired_os_machine_uuid", "os_machine_uuid_ref"], ["desired_os_machine_uuid", "related_os_machine_uuid_ref"], ["os_machine_uuid_ref", "related_os_machine_uuid_ref"], ["desired_ip", "ip_ref"], ["desired_ip", "related_ip_ref"], ["desired_ip", "scoped_ip_ref"], ["ip_ref", "related_ip_ref"], ["ip_ref", "scoped_ip_ref"], ["related_ip_ref", "scoped_ip_ref"], ["desired_is_managed", "managed_ref"], ["desired_model", "model_ref"], ["desired_model", "model_identifier_ref"], ["model_ref", "model_identifier_ref"], ["desired_vendor_name", "vendor_name_ref"], ["desired_vendor_name", "vendor_organization_name_ref"], ["vendor_name_ref", "vendor_organization_name_ref"], ["desired_eid", "eid_ref"], ["desired_iccid", "iccid_ref"], ["desired_mac_vendor", "nic_vendor_ref"], ["desired_region", "region_ref"], ["desired_vlan_uid", "vlan_ref"], ["desired_uid_numeric", "numeric_uid_ref"], ["desired_type", "type_ref"], ["desired_type", "unmapped_type_code"], ["type_ref", "unmapped_type_code"], ["desired_type_label", "type_label_ref"], ["desired_risk_label", "risk_static_label_ref"], ["desired_risk_label", "risk_calculated_label_ref"], ["risk_static_label_ref", "risk_calculated_label_ref"], ["desired_risk_level", "unmapped_risk_code"], ["desired_risk_level", "risk_static_level_ref"], ["desired_risk_level", "risk_calculated_level_ref"], ["unmapped_risk_code", "risk_static_level_ref"], ["unmapped_risk_code", "risk_calculated_level_ref"], ["risk_static_level_ref", "risk_calculated_level_ref"], ["desired_risk_score", "desired_risk_score_decimal"], ["desired_risk_score", "risk_static_score_ref"], ["desired_risk_score", "risk_calculated_score_ref"], ["desired_risk_score", "risk_static_score_norm_ref"], ["desired_risk_score", "risk_calculated_score_norm_ref"], ["desired_risk_score_decimal", "risk_static_score_ref"], ["desired_risk_score_decimal", "risk_calculated_score_ref"], ["desired_risk_score_decimal", "risk_static_score_norm_ref"], ["desired_risk_score_decimal", "risk_calculated_score_norm_ref"], ["risk_static_score_ref", "risk_calculated_score_ref"], ["risk_static_score_ref", "risk_static_score_norm_ref"], ["risk_static_score_ref", "risk_calculated_score_norm_ref"], ["risk_calculated_score_ref", "risk_static_score_norm_ref"], ["risk_calculated_score_ref", "risk_calculated_score_norm_ref"], ["risk_static_score_norm_ref", "risk_calculated_score_norm_ref"], ["desired_mac", "mac_ref"]],
"dependent_values" = [{
"field" = "unmapped_type_code",
"equals" = 99,
"any_of" = [["desired_type_label"], ["type_label_ref"]]
}],
"variant" = {
"field" = "current_native_scope",
"required" = false,
"untagged" = {
"forbidden" = ["current_native_ref"]
},
"cases" = {
"primary" = ecspect_shared_1,
"target" = ecspect_shared_1
}
}
}
 in
{
  body = device & {
    fields | force = device.fields & { desired_organization = organization_component.body, desired_groups = groups_component.groups_body, desired_pool = groups_component.pool_body, location = location_component.body, agents = agents_component.body, container = container_component.body, hardware = hardware_component.body, network_interfaces = interfaces_component.body, peripheral_devices = peripherals_component.body, os = os_body, image = image_body & { fields | force = image_body.fields & { tags = tag, desired_tags = tag } } },
    not_together | force = device.not_together @ [["group_refs", "desired_groups"], ["pool_ref", "desired_pool"]],
  },
  record_references = c.fields {device_organization = organization_component.record_references, device_groups = groups_component.record_references, hardware = hardware_component.record_references, interfaces = interfaces_component.record_references, peripherals = peripherals_component.record_references, agents = agents_component.record_references, policies = (import "requested-device/agent-policies.ncl").record_references, groups = (import "requested-device/agent-policy-groups.ncl").record_references, container = container_component.record_references, images = (import "requested-device/container-images.ncl").record_references, fingerprints = (import "requested-device/container-fingerprints.ncl").record_references},
  record_json_text = (import "requested-device/agent-policies.ncl").record_json_text,
}

let ecspect_shared_55 = {"forbidden"=["size","ecspect.kind.unmapped_code","ecspect.kind.specialization","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_56 = {"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128"]} in
let ecspect_shared_57 = ["ecspect.network_interface","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_58 = {"fields"={"imported_symbol_refs"={"cardinality"="array","required"=true}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_59 = {"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_60 = {"cardinality"="array","fields"={"name"={"flattened_value"="string","required"=true,"cardinality"="scalar","min_length"=0}}} in
let ecspect_shared_61 = {"fields"={"embedded_name"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["internal_name_ref"]} in
let ecspect_shared_62 = {"required"=true,"cardinality"="array","keyword_tuple"=["string"]} in
let ecspect_shared_63 = {"cardinality"="scalar","allowed_values"=["file","dir","char_device","block_device","socket","fifo","symlink"]} in
let ecspect_shared_64 = {"fields"={"name"={"flattened_value"="string","cardinality"="scalar","required"=true,"min_length"=0}}} in
let ecspect_shared_65 = ["ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_66 = {"fields"={"reported_version"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["version_ref"]} in
let ecspect_shared_67 = {"fields"={"thread.id"={"required"=true,"cardinality"="scalar"}}} in
let ecspect_shared_0 = {"fields"={"name"={"cardinality"="scalar","required"=true},"type"=ecspect_shared_63,"path"={"cardinality"="scalar"},"extension"={"cardinality"="scalar"},"size"={"cardinality"="scalar"},"accessed"={"date_pair"=true},"created"={"date_pair"=true},"mtime"={"date_pair"=true},"mime_type"={"cardinality"="scalar"},"directory"={"cardinality"="scalar"},"owner"={"cardinality"="scalar"},"uid"={"cardinality"="scalar"},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"attributes"={"cardinality"="array"},"ecspect.details"={"cardinality"="scalar","fields"={"is_deleted"={"cardinality"="scalar"},"is_public"={"cardinality"="scalar"},"security_descriptor"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"attribute_mask"={"cardinality"="scalar"},"storage_class"={"cardinality"="scalar"},"volume"={"cardinality"="scalar"},"attribute_mask_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["attribute_mask","attribute_mask_decimal"]]},"ecspect.confidentiality"={"cardinality"="scalar","fields"={"level"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["level","unmapped_code"]]},"ecspect.drive"={"cardinality"="scalar","fields"={"kind"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["kind","unmapped_code"]]},"ecspect.encryption"={"cardinality"="scalar","fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"key_length"={"cardinality"="scalar"},"key_uid"={"cardinality"="scalar"},"encryption_type"={"cardinality"="scalar"},"key_length_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["algorithm","unmapped_algorithm_code"],["key_length","key_length_decimal"]]},"ecspect.tags"={"cardinality"="array","fields"={"key"={"cardinality"="scalar","required"=true},"value"={"cardinality"="scalar"},"values"={"cardinality"="array"}},"any_of"=[["value"],["values"]]},"ecspect.attribute_observation.reported"={"cardinality"="array"},"origin_url"={"cardinality"="scalar"},"origin_referrer_url"={"cardinality"="scalar"},"ecspect.download"={"cardinality"="scalar"},"ecspect.download.reported"={"cardinality"="scalar","allowed_values"=[true]},"ecspect.download.kind"={"cardinality"="scalar"},"ecspect.download.label"={"cardinality"="scalar"},"ecspect.download.unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"code_signature"={"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={},"trusted"={},"valid"={}},"forbidden"=["ecspect.details","ecspect.digest"]},"cases"={"digital_signature"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={"date_pair"=true},"trusted"={},"valid"={},"ecspect.details"={"cardinality"="scalar","required"=true,"fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"serialization"={"cardinality"="scalar"},"serialization_label"={"cardinality"="scalar"},"unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"assessment"={"cardinality"="scalar"},"assessment_label"={"cardinality"="scalar"},"unmapped_assessment_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"one_of"=[["algorithm"],["unmapped_algorithm_code"]],"not_together"=[["serialization","unmapped_serialization_code"],["assessment","unmapped_assessment_code"]]},"ecspect.digest.context"={"cardinality"="scalar"},"ecspect.digest"={"cardinality"="scalar","fields"={"value_ref"={"cardinality"="scalar"}}}},"variant"={"field"="ecspect.digest.context","required"=false,"untagged"={},"cases"={"message_digest"={"fields"={"digest_algorithm"=ecspect_shared_56,"ecspect.digest.algorithm_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,18,19,20,99]},"ecspect.digest.encoding"={"cardinality"="scalar"},"ecspect.digest.encoding_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.serialization"={"cardinality"="scalar"},"ecspect.digest.serialization_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.value_ref"={"cardinality"="scalar","required"=true}},"one_of"=[["digest_algorithm"],["ecspect.digest.unmapped_algorithm_code"]],"not_together"=[["ecspect.digest.encoding","ecspect.digest.unmapped_encoding_code"],["ecspect.digest.serialization","ecspect.digest.unmapped_serialization_code"]]}}},"dependent_any_of"={"ecspect.digest"=[["ecspect.digest.context"]]}}}}},"x509"={"cardinality"="scalar_or_array","fields"={"alternative_names"={},"issuer.common_name"={},"issuer.country"={},"issuer.distinguished_name"={},"issuer.locality"={},"issuer.organization"={},"issuer.organizational_unit"={},"issuer.state_or_province"={},"not_after"={},"not_before"={},"public_key_algorithm"={},"public_key_curve"={},"public_key_exponent"={},"public_key_size"={},"serial_number"={"lexical"="x509_serial"},"signature_algorithm"={},"subject.common_name"={},"subject.country"={},"subject.distinguished_name"={},"subject.locality"={},"subject.organization"={},"subject.organizational_unit"={},"subject.state_or_province"={},"version_number"={},"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"forbidden"=["ecspect.details","ecspect.san"]},"cases"={"digital_certificate"={"fields"={"issuer.distinguished_name"={"required"=true,"cardinality"="scalar"},"serial_number"={"cardinality"="scalar"},"subject.distinguished_name"={"cardinality"="scalar"},"version_number"={"cardinality"="scalar"},"not_after"={"date_pair"=true},"ecspect.details"={"cardinality"="scalar"},"ecspect.details.created_time"={"cardinality"="scalar"},"ecspect.details.created_time_dt"={"cardinality"="scalar","lexical"="ocsf_datetime"},"ecspect.details.is_self_signed"={"cardinality"="scalar"},"ecspect.details.unmapped_serial_number"={"cardinality"="scalar"}},"one_of"=[["serial_number"],["ecspect.details.unmapped_serial_number"]],"forbidden"=["ecspect.san"]},"certificate_san"={"fields"={"alternative_names"={"required"=true,"cardinality"="array","min_items"=1,"max_items"=1},"ecspect.san"={"required"=true,"cardinality"="scalar","fields"={"type"={"required"=true,"cardinality"="scalar"}}}},"forbidden"=["ecspect.details"]}}}},"ecspect.download.source_endpoint_ref"={"cardinality"="scalar"}},"variant"={"field"="type","required"=false,"cases"={"file"={"forbidden"=["ecspect.kind.unmapped_code","ecspect.details.reported_data_bytes"]},"dir"=ecspect_shared_55,"symlink"=ecspect_shared_55,"char_device"=ecspect_shared_55,"block_device"=ecspect_shared_55,"socket"=ecspect_shared_55,"fifo"=ecspect_shared_55},"untagged"={"fields"={"ecspect.kind.unmapped_code"={"cardinality"="scalar","required"=true,"allowed_values"=[0,99]}},"forbidden"=["size","ecspect.kind.specialization"]}},"dependent_any_of"={"ecspect.attribute_observation.reported"=[["attributes"]],"ecspect.download"=[["ecspect.download.reported","origin_url"],["ecspect.download.reported","ecspect.download.kind"],["ecspect.download.reported","ecspect.download.unmapped_code"],["ecspect.download.reported","ecspect.download.source_endpoint_ref"]]},"not_together"=[["ecspect.download.kind","ecspect.download.unmapped_code"]],"forbidden"=["ecspect.fingerprint"]} in
let ecspect_shared_1 = {"ecspect.context.role"={"cardinality"="scalar"},"pe.imports"=ecspect_shared_64,"elf.imports"=ecspect_shared_64,"macho.imports"=ecspect_shared_64,"pe.original_file_name"={"cardinality"="scalar","min_length"=0},"pe.file_version"={"cardinality"="scalar","min_length"=0},"ecspect.binary_observation"={"cardinality"="scalar","fields"={"import_format"={"cardinality"="scalar"},"imported_symbol_refs"={"cardinality"="array"},"internal_name_ref"={"cardinality"="scalar"},"version_ref"={"cardinality"="scalar"},"embedded_name"={"cardinality"="scalar","min_length"=0},"reported_version"={"cardinality"="scalar","min_length"=0},"embedded_name_kind"={"cardinality"="scalar"},"version_kind"={"cardinality"="scalar"},"other_import_kind"={"cardinality"="scalar"},"other_imports"={"cardinality"="array","min_length"=0}},"variant"={"field"="import_format","required"=false,"cases"={"pe"=ecspect_shared_58,"elf"=ecspect_shared_58,"macho"=ecspect_shared_58,"pe_go"=ecspect_shared_59,"elf_go"=ecspect_shared_59,"macho_go"=ecspect_shared_59,"other"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["non_native"]}},"forbidden"=["imported_symbol_refs"]},"unresolved"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["unresolved"]}},"forbidden"=["imported_symbol_refs"]},"mixed"={"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}}}},"untagged"={"forbidden"=["imported_symbol_refs","other_imports","other_import_kind"]}},"value_variants"=[{"field"="embedded_name_kind","required"=false,"cases"={"windows_internal_name"=ecspect_shared_61,"non_pe"=ecspect_shared_61,"unresolved"=ecspect_shared_61},"untagged"={"forbidden"=["embedded_name"]}},{"field"="version_kind","required"=false,"cases"={"non_pe"=ecspect_shared_66,"unresolved"=ecspect_shared_66},"untagged"={"forbidden"=["reported_version"]}}],"dependent_any_of"={"other_imports"=[["other_import_kind"]],"other_import_kind"=[["other_imports"]]}},"pe.go_imports"=ecspect_shared_60,"elf.go_imports"=ecspect_shared_60,"macho.go_imports"=ecspect_shared_60} in
let ecspect_shared_2 = {"cardinality"="scalar"} in
let ecspect_shared_3 = {"forbidden"=ecspect_shared_65} in
let ecspect_shared_4 = ecspect_shared_65 in
let ecspect_shared_5 = {"forbidden"=["pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_6 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_7 = {"producer"={"fields"={"entity_id"=ecspect_shared_62}},"common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["uuid"]}}},"producer_common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid"]}}},"producer_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_common_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid","long_decimal"]}}}} in
let ecspect_shared_8 = {"forbidden"=ecspect_shared_57} in
let ecspect_shared_9 = ["type","sub_type","ecspect.policy","ecspect.classification","ecspect.resource","ecspect.check","ecspect.assessment","ecspect.kb_article","ecspect.patch_timespan","ecspect.job","ecspect.classification_sources","ecspect.network_interface","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_10 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_11 = {"legacy"=ecspect_shared_67,"current"=ecspect_shared_67,"legacy_current"={"fields"={"thread.id"={"required"=true,"cardinality"="array","min_items"=2,"max_items"=2}}}} in
let ecspect_shared_12 = ["ecspect.policy","ecspect.classification","ecspect.resource","ecspect.check","ecspect.assessment","ecspect.kb_article","ecspect.patch_timespan","ecspect.ai_model","ecspect.classification_sources","ecspect.network_interface","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_13 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_14 = {"cardinality"="scalar","allowed_values"=["windows_command_prompt","powershell","python","javascript","vbscript","unix_shell","vba"]} in
let ecspect_shared_15 = {"cardinality"="scalar","lexical"="ocsf_datetime"} in
let ecspect_shared_16 = [["ecspect.network_interface.subnet_prefix","ecspect.network_interface.subnet_prefix_decimal"],["ecspect.network_interface.source.type_kind_ref","ecspect.network_interface.source.type_unmapped_code"]] in
let ecspect_shared_17 = {"ecspect.context.role"={"cardinality"="scalar"}} in
let ecspect_shared_18 = [{"field"="ecspect.network_interface.source.type_unmapped_code","equals"=99,"any_of"=[["ecspect.network_interface.source.type_label_ref"]]}] in
let ecspect_shared_19 = {"cardinality"="array"} in
let ecspect_shared_20 = ["ecspect.policy","ecspect.ai_model","ecspect.network_interface.hostname","ecspect.network_interface.hostname_ref","ecspect.network_interface.ip","ecspect.network_interface.ip_ref"] in
let ecspect_shared_21 = [["ecspect.network_interface.source.uid_ref"],["ecspect.network_interface.source.name_ref"],["ecspect.network_interface.source.ip_ref"],["ecspect.network_interface.mac"],["ecspect.network_interface.source.hostname_ref"]] in
let ecspect_shared_22 = {"ecspect.fingerprint.unmapped_algorithm_code"=[["ecspect.fingerprint.unmapped_value"]],"ecspect.fingerprint.unmapped_value"=[["ecspect.fingerprint.unmapped_algorithm_code"]]} in
let ecspect_shared_23 = {"cardinality"="scalar","raw_type"="long"} in
let ecspect_shared_24 = [["ecspect.fingerprint.encoding","ecspect.fingerprint.unmapped_encoding_code"],["ecspect.fingerprint.serialization","ecspect.fingerprint.unmapped_serialization_code"],["ecspect.fingerprint.algorithm","ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_25 = {"field"="ecspect.fingerprint.algorithm","equals"="quickxorhash","any_of"=[["hash.quickxorhash"]]} in
let ecspect_shared_26 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_224","any_of"=[["hash.sha512_224"]]} in
let ecspect_shared_27 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_256","any_of"=[["hash.sha512_256"]]} in
let ecspect_shared_28 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_224","any_of"=[["hash.sha3_224"]]} in
let ecspect_shared_29 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_256","any_of"=[["hash.sha3_256"]]} in
let ecspect_shared_30 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_384","any_of"=[["hash.sha3_384"]]} in
let ecspect_shared_31 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_512","any_of"=[["hash.sha3_512"]]} in
let ecspect_shared_32 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_128","any_of"=[["hash.xxh3_128"]]} in
let ecspect_shared_33 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_64","any_of"=[["hash.xxh3_64"]]} in
let ecspect_shared_34 = {"field"="ecspect.fingerprint.algorithm","equals"="sha224","any_of"=[["hash.sha224"]]} in
let ecspect_shared_35 = {"field"="ecspect.fingerprint.algorithm","equals"="sha256","any_of"=[["hash.sha256"]]} in
let ecspect_shared_36 = {"field"="ecspect.fingerprint.algorithm","equals"="sha384","any_of"=[["hash.sha384"]]} in
let ecspect_shared_37 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512","any_of"=[["hash.sha512"]]} in
let ecspect_shared_38 = {"field"="ecspect.fingerprint.algorithm","equals"="ssdeep","any_of"=[["hash.ssdeep"]]} in
let ecspect_shared_39 = {"cardinality"="scalar","required"=true,"minimum"=0,"maximum"=65535} in
let ecspect_shared_40 = {"field"="ecspect.fingerprint.algorithm","equals"="sha1","any_of"=[["hash.sha1"]]} in
let ecspect_shared_41 = {"field"="ecspect.fingerprint.algorithm","equals"="tlsh","any_of"=[["hash.tlsh"]]} in
let ecspect_shared_42 = {"field"="ecspect.fingerprint.algorithm","equals"="md5","any_of"=[["hash.md5"]]} in
let ecspect_shared_43 = {"raw.uid_numeric"=[["id"]]} in
let ecspect_shared_44 = {"raw.uid_numeric"=[["id","ecspect.network_interface.source.uid_ref"]]} in
let ecspect_shared_45 = {"cardinality"="array","lexical"="environment_binding"} in
let ecspect_shared_46 = {"cardinality"="scalar","allowed_values"=["task_scheduler","cron","systemd","launchd"]} in
let ecspect_shared_47 = {"allowed_values"=["task_scheduler","cron","systemd","launchd"]} in
let ecspect_shared_48 = [["ecspect.fingerprint.algorithm"],["ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_49 = {"cardinality"="array","minimum"=0} in
let ecspect_shared_50 = {"untagged"=true,"max_occurrences"=1,"cases"=["source_file"]} in
let ecspect_shared_51 = [["ecspect.environment.reported_bindings","ecspect.environment.capture"]] in
let ecspect_shared_52 = [["protocol_num","protocol_num_decimal"]] in
let ecspect_shared_53 = {"untagged"=true,"max_occurrences"=1} in
let ecspect_shared_54 = [["ecspect.environment.reported_bindings"]] in
let c = import "../../../../composition.ncl" in
let reported = import "../../../../startup-reported-enums.ncl" in
# evidence selection / startup_item: complete local source facts and their owned rules.
{
  "cases" = {
    "startup_item" = {
      "fields" = {
        "group" = {
          "fields" = {
            "ecspect.group" = {
              "cardinality" = "scalar",
              "fields" = {
                "privilege_layout" = {
                  "cardinality" = "scalar",
                  "allowed_values" = [
                    "empty",
                    "native_user",
                    "native_target_user",
                    "native_effective_user",
                    "native_service",
                    "native_origin_service",
                    "native_target_service",
                  ],
                },
              },
              "forbidden" = ["primary_subject_ref", "type_ref"],
            },
          },
        },
        "entity.name" = ecspect_shared_10,
        "entity.target" = {
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_17,
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "untagged" = {
              "fields" = {
                "id" = {
                  "cardinality" = "scalar",
                },
                "name" = {
                  "cardinality" = "scalar",
                },
                "sub_type" = ecspect_shared_46,
              },
              "any_of" = [
                ["name"],
                ["sub_type"],
              ],
              "forbidden" = [
                "ecspect.policy",
                "ecspect.job",
                "ecspect.network_interface.source",
                "ecspect.network_interface.open_ports",
                "ecspect.network_interface.subnet_prefix_decimal",
                "ecspect.network_interface.hostname",
                "ecspect.network_interface.ip",
              ],
            },
            "cases" = {
              "classification_policy" = {
                "fields" = {
                  "id" = ecspect_shared_2,
                  "name" = ecspect_shared_2,
                  "sub_type" = ecspect_shared_2,
                  "raw" = ecspect_shared_2,
                  "ecspect.policy" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "description" = ecspect_shared_2,
                      "version" = ecspect_shared_2,
                      "is_applied" = ecspect_shared_2,
                    },
                  },
                },
                "any_of" = [
                  ["id"],
                  ["name"],
                  ["sub_type"],
                ],
                "forbidden" = [
                  "ecspect.classification",
                  "ecspect.resource",
                  "ecspect.check",
                  "ecspect.assessment",
                  "ecspect.kb_article",
                  "ecspect.patch_timespan",
                  "ecspect.job",
                  "ecspect.classification_sources",
                  "ecspect.network_interface",
                  "ecspect.network_interface.hostname",
                  "ecspect.network_interface.hostname_ref",
                  "ecspect.network_interface.ip",
                  "ecspect.network_interface.ip_ref",
                ],
              },
              "file_entity" = {
                "fields" = {
                  "id" = ecspect_shared_2,
                  "raw.uid_numeric" = ecspect_shared_23,
                  "raw.xattributes" = {
                    "cardinality" = "scalar",
                    "raw_type" = "object",
                  },
                },
                "any_of" = [
                  ["id"],
                  ["raw.xattributes"],
                ],
                "dependent_any_of" = ecspect_shared_43,
                "forbidden" = ecspect_shared_9,
              },
              "signature_developer" = {
                "fields" = {
                  "id" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_9,
              },
              "certificate_identity" = {
                "fields" = {
                  "id" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_9,
              },
              "credential" = {
                "forbidden" = [
                  "ecspect.job",
                  "ecspect.network_interface",
                  "ecspect.network_interface.hostname",
                  "ecspect.network_interface.hostname_ref",
                  "ecspect.network_interface.ip",
                  "ecspect.network_interface.ip_ref",
                ],
              },
              "scheduled_job" = {
                "fields" = {
                  "ecspect.job.command_line" = ecspect_shared_2,
                  "ecspect.job.description" = ecspect_shared_2,
                  "ecspect.job.created_at" = ecspect_shared_2,
                  "ecspect.job.last_run_at" = ecspect_shared_2,
                  "ecspect.job.next_run_at" = ecspect_shared_2,
                  "ecspect.job.run_state" = ecspect_shared_2,
                  "ecspect.job.run_state_label" = ecspect_shared_2,
                  "ecspect.job.unmapped_run_state_code" = ecspect_shared_6,
                  "ecspect.job.type_layout" = ecspect_shared_2,
                  "ecspect.job.unmapped_type_code" = ecspect_shared_6,
                  "ecspect.job.created_at_text" = ecspect_shared_15,
                  "ecspect.job.last_run_at_text" = ecspect_shared_15,
                  "ecspect.job.next_run_at_text" = ecspect_shared_15,
                  "ecspect.job.action_refs" = ecspect_shared_19,
                  "ecspect.job.trigger_refs" = ecspect_shared_19,
                  "ecspect.job.file_ref" = ecspect_shared_2,
                  "ecspect.job.creator_user_ref" = ecspect_shared_2,
                  "id" = ecspect_shared_2,
                  "name" = ecspect_shared_2,
                  "sub_type" = {},
                },
                "any_of" = [
                  ["name"],
                  ["sub_type"],
                  ["ecspect.job.unmapped_type_code"],
                ],
                "not_together" = [
                  ["ecspect.job.run_state", "ecspect.job.unmapped_run_state_code"],
                ],
                "variant" = {
                  "field" = "ecspect.job.type_layout",
                  "required" = false,
                  "untagged" = {
                    "fields" = {
                      "sub_type" = ecspect_shared_46,
                      "ecspect.job.unmapped_type_code" = {},
                    },
                    "not_together" = [
                      ["sub_type", "ecspect.job.unmapped_type_code"],
                    ],
                  },
                  "cases" = {
                    "kind" = {
                      "fields" = {
                        "sub_type" = {
                          "required" = true,
                          "cardinality" = "array",
                          "keyword_tuple" = [
                            ecspect_shared_47,
                          ],
                        },
                      },
                      "forbidden" = ["ecspect.job.unmapped_type_code"],
                    },
                    "label" = {
                      "fields" = {
                        "sub_type" = ecspect_shared_62,
                        "name" = {},
                        "ecspect.job.unmapped_type_code" = {},
                      },
                      "any_of" = [
                        ["name"],
                        ["ecspect.job.unmapped_type_code"],
                      ],
                    },
                    "kind_label" = {
                      "fields" = {
                        "sub_type" = {
                          "required" = true,
                          "cardinality" = "array",
                          "keyword_tuple" = [
                            ecspect_shared_47,
                            "string",
                          ],
                        },
                      },
                      "forbidden" = ["ecspect.job.unmapped_type_code"],
                    },
                  },
                },
                "forbidden" = ecspect_shared_57,
              },
              "network_interface" = {
                "fields" = {
                  "id" = ecspect_shared_2,
                  "name" = {},
                  "sub_type" = {},
                  "raw.uid_numeric" = ecspect_shared_23,
                  "ecspect.network_interface.mac" = ecspect_shared_2,
                  "ecspect.network_interface.namespace" = ecspect_shared_2,
                  "ecspect.network_interface.subnet_prefix" = ecspect_shared_2,
                  "ecspect.network_interface.subnet_prefix_decimal" = ecspect_shared_13,
                  "ecspect.network_interface.source" = ecspect_shared_10,
                  "ecspect.network_interface.open_ports" = {
                    "cardinality" = "array",
                    "fields" = {
                      "port" = ecspect_shared_39,
                      "protocol_name" = ecspect_shared_2,
                      "protocol_num" = ecspect_shared_2,
                      "protocol_num_decimal" = ecspect_shared_13,
                    },
                    "not_together" = ecspect_shared_52,
                  },
                  "ecspect.network_interface.source.uid_ref" = ecspect_shared_2,
                  "ecspect.network_interface.source.name_ref" = ecspect_shared_2,
                  "ecspect.network_interface.source.type_kind_ref" = ecspect_shared_2,
                  "ecspect.network_interface.source.type_label_ref" = ecspect_shared_2,
                  "ecspect.network_interface.source.type_unmapped_code" = ecspect_shared_6,
                  "ecspect.network_interface.source.hostname_ref" = ecspect_shared_2,
                  "ecspect.network_interface.source.ip_ref" = ecspect_shared_2,
                },
                "any_of" = ecspect_shared_21,
                "dependent_any_of" = ecspect_shared_44,
                "not_together" = ecspect_shared_16,
                "forbidden" = ecspect_shared_20,
                "dependent_values" = ecspect_shared_18,
              },
              "peripheral" = {
                "fields" = {
                  "id" = ecspect_shared_2,
                  "name" = ecspect_shared_10,
                  "raw.uid_numeric" = ecspect_shared_23,
                },
                "dependent_any_of" = ecspect_shared_43,
                "forbidden" = ecspect_shared_12,
              },
              "iam_role" = ecspect_shared_3,
              "resource" = ecspect_shared_3,
              "session" = ecspect_shared_3,
              "query_info" = ecspect_shared_3,
              "sensor" = ecspect_shared_3,
              "ai_model" = ecspect_shared_3,
              "ai_agent" = ecspect_shared_3,
              "databucket" = ecspect_shared_3,
              "database" = ecspect_shared_3,
              "data_table" = ecspect_shared_3,
              "scim_resource" = ecspect_shared_3,
              "sso_resource" = ecspect_shared_3,
              "security_control_scan" = ecspect_shared_3,
              "script" = {
                "fields" = {
                  "id" = ecspect_shared_2,
                  "name" = ecspect_shared_2,
                  "sub_type" = ecspect_shared_14,
                },
                "forbidden" = ecspect_shared_4,
              },
            },
          },
          "presence" = ecspect_shared_53,
        },
        "file" = {
          "required" = false,
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_1,
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "untagged" = {
              "fields" = {
                "name" = ecspect_shared_10,
                "path" = {
                  "cardinality" = "scalar",
                },
                "extension" = {
                  "cardinality" = "scalar",
                },
                "size" = {
                  "cardinality" = "scalar",
                },
                "accessed" = {
                  "cardinality" = "scalar",
                },
                "created" = {
                  "cardinality" = "scalar",
                },
                "mtime" = {
                  "cardinality" = "scalar",
                },
                "mime_type" = {
                  "cardinality" = "scalar",
                },
                "directory" = {
                  "cardinality" = "scalar",
                },
                "owner" = {
                  "cardinality" = "scalar",
                },
                "uid" = {
                  "cardinality" = "scalar",
                },
                "hash.md5" = {
                  "cardinality" = "scalar",
                },
                "hash.sha1" = {
                  "cardinality" = "scalar",
                },
                "hash.sha256" = {
                  "cardinality" = "scalar",
                },
                "attributes" = {},
                "type" = ecspect_shared_63,
              },
              "forbidden" = ["ecspect.fingerprint"],
              "variant" = {
                "field" = "type",
                "required" = false,
                "cases" = {
                  "file" = {},
                  "dir" = ecspect_shared_5,
                  "char_device" = ecspect_shared_5,
                  "block_device" = ecspect_shared_5,
                  "socket" = ecspect_shared_5,
                  "fifo" = ecspect_shared_5,
                  "symlink" = ecspect_shared_5,
                },
              },
            },
            "cases" = {
              "malware_path" = {
                "fields" = {
                  "path" = ecspect_shared_10,
                },
                "forbidden" = [
                  "ecspect.classification",
                  "ecspect.attribute_observation",
                  "ecspect.details",
                  "ecspect.confidentiality",
                  "ecspect.drive",
                  "ecspect.encryption",
                  "ecspect.tags",
                  "ecspect.kind",
                  "ecspect.download",
                  "code_signature",
                  "ecspect.fingerprint",
                  "x509",
                  "pe.imports",
                  "elf.imports",
                  "macho.imports",
                  "pe.original_file_name",
                  "pe.file_version",
                  "ecspect.binary_observation",
                  "pe.go_imports",
                  "elf.go_imports",
                  "macho.go_imports",
                  "ecspect.classification_sources",
                ],
              },
              "infected_file" = ecspect_shared_0,
              "file_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_2,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_2,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_algorithm_code" = {
                    "cardinality" = "scalar",
                    "allowed_values" = [0, 19, 20, 99],
                  },
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_2,
                  "ecspect.fingerprint.encoding" = ecspect_shared_2,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_6,
                  "ecspect.fingerprint.serialization" = ecspect_shared_2,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_6,
                  "hash.md5" = ecspect_shared_2,
                  "hash.sha1" = ecspect_shared_2,
                  "hash.sha256" = ecspect_shared_2,
                  "hash.sha512" = ecspect_shared_2,
                  "hash.ssdeep" = ecspect_shared_2,
                  "hash.tlsh" = ecspect_shared_2,
                  "hash.quickxorhash" = ecspect_shared_2,
                  "hash.sha224" = ecspect_shared_2,
                  "hash.sha384" = ecspect_shared_2,
                  "hash.sha512_224" = ecspect_shared_2,
                  "hash.sha512_256" = ecspect_shared_2,
                  "hash.sha3_224" = ecspect_shared_2,
                  "hash.sha3_256" = ecspect_shared_2,
                  "hash.sha3_384" = ecspect_shared_2,
                  "hash.sha3_512" = ecspect_shared_2,
                  "hash.xxh3_64" = ecspect_shared_2,
                  "hash.xxh3_128" = ecspect_shared_2,
                  "pe.imphash" = ecspect_shared_2,
                },
                "not_together" = ecspect_shared_24,
                "forbidden" = [
                  "ecspect.classification",
                  "ecspect.attribute_observation",
                  "ecspect.details",
                  "ecspect.confidentiality",
                  "ecspect.drive",
                  "ecspect.encryption",
                  "ecspect.tags",
                  "ecspect.kind",
                  "ecspect.download",
                  "code_signature",
                  "hash.cdhash",
                  "x509",
                  "pe.imports",
                  "elf.imports",
                  "macho.imports",
                  "pe.original_file_name",
                  "pe.file_version",
                  "ecspect.binary_observation",
                  "pe.go_imports",
                  "elf.go_imports",
                  "macho.go_imports",
                  "ecspect.classification_sources",
                ],
                "one_of" = [
                  ["hash.md5"],
                  ["hash.sha1"],
                  ["hash.sha256"],
                  ["hash.sha512"],
                  ["hash.ssdeep"],
                  ["hash.tlsh"],
                  ["hash.quickxorhash"],
                  ["hash.sha224"],
                  ["hash.sha384"],
                  ["hash.sha512_224"],
                  ["hash.sha512_256"],
                  ["hash.sha3_224"],
                  ["hash.sha3_256"],
                  ["hash.sha3_384"],
                  ["hash.sha3_512"],
                  ["hash.xxh3_64"],
                  ["hash.xxh3_128"],
                  ["pe.imphash"],
                  ["ecspect.fingerprint.unmapped_value"],
                ],
                "any_of" = ecspect_shared_48,
                "dependent_values" = [
                  ecspect_shared_42,
                  ecspect_shared_40,
                  ecspect_shared_35,
                  ecspect_shared_37,
                  ecspect_shared_38,
                  ecspect_shared_41,
                  ecspect_shared_25,
                  ecspect_shared_34,
                  ecspect_shared_36,
                  ecspect_shared_26,
                  ecspect_shared_27,
                  ecspect_shared_28,
                  ecspect_shared_29,
                  ecspect_shared_30,
                  ecspect_shared_31,
                  ecspect_shared_33,
                  ecspect_shared_32,
                  {
                    "field" = "ecspect.fingerprint.algorithm",
                    "equals" = "imphash",
                    "any_of" = [
                      ["pe.imphash"],
                    ],
                  },
                ],
                "dependent_any_of" = ecspect_shared_22,
              },
              "certificate_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_2,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_56,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_algorithm_code" = {
                    "cardinality" = "scalar",
                    "allowed_values" = [0, 18, 19, 20, 99],
                  },
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_2,
                  "ecspect.fingerprint.encoding" = ecspect_shared_2,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_6,
                  "ecspect.fingerprint.serialization" = ecspect_shared_2,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_2,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_6,
                  "hash.md5" = ecspect_shared_2,
                  "hash.sha1" = ecspect_shared_2,
                  "hash.sha256" = ecspect_shared_2,
                  "hash.sha512" = ecspect_shared_2,
                  "hash.ssdeep" = ecspect_shared_2,
                  "hash.tlsh" = ecspect_shared_2,
                  "hash.quickxorhash" = ecspect_shared_2,
                  "hash.sha224" = ecspect_shared_2,
                  "hash.sha384" = ecspect_shared_2,
                  "hash.sha512_224" = ecspect_shared_2,
                  "hash.sha512_256" = ecspect_shared_2,
                  "hash.sha3_224" = ecspect_shared_2,
                  "hash.sha3_256" = ecspect_shared_2,
                  "hash.sha3_384" = ecspect_shared_2,
                  "hash.sha3_512" = ecspect_shared_2,
                  "hash.xxh3_64" = ecspect_shared_2,
                  "hash.xxh3_128" = ecspect_shared_2,
                },
                "not_together" = ecspect_shared_24,
                "forbidden" = [
                  "ecspect.classification",
                  "ecspect.attribute_observation",
                  "ecspect.details",
                  "ecspect.confidentiality",
                  "ecspect.drive",
                  "ecspect.encryption",
                  "ecspect.tags",
                  "ecspect.kind",
                  "ecspect.download",
                  "code_signature",
                  "hash.cdhash",
                  "x509",
                  "pe.imphash",
                  "pe.imports",
                  "elf.imports",
                  "macho.imports",
                  "pe.original_file_name",
                  "pe.file_version",
                  "ecspect.binary_observation",
                  "pe.go_imports",
                  "elf.go_imports",
                  "macho.go_imports",
                  "ecspect.classification_sources",
                ],
                "one_of" = [
                  ["hash.md5"],
                  ["hash.sha1"],
                  ["hash.sha256"],
                  ["hash.sha512"],
                  ["hash.ssdeep"],
                  ["hash.tlsh"],
                  ["hash.quickxorhash"],
                  ["hash.sha224"],
                  ["hash.sha384"],
                  ["hash.sha512_224"],
                  ["hash.sha512_256"],
                  ["hash.sha3_224"],
                  ["hash.sha3_256"],
                  ["hash.sha3_384"],
                  ["hash.sha3_512"],
                  ["hash.xxh3_64"],
                  ["hash.xxh3_128"],
                  ["ecspect.fingerprint.unmapped_value"],
                ],
                "any_of" = ecspect_shared_48,
                "dependent_values" = [
                  ecspect_shared_42,
                  ecspect_shared_40,
                  ecspect_shared_35,
                  ecspect_shared_37,
                  ecspect_shared_38,
                  ecspect_shared_41,
                  ecspect_shared_25,
                  ecspect_shared_34,
                  ecspect_shared_36,
                  ecspect_shared_26,
                  ecspect_shared_27,
                  ecspect_shared_28,
                  ecspect_shared_29,
                  ecspect_shared_30,
                  ecspect_shared_31,
                  ecspect_shared_33,
                  ecspect_shared_32,
                ],
                "dependent_any_of" = ecspect_shared_22,
              },
              "source_file" = ecspect_shared_0,
              "related_file" = ecspect_shared_0,
            },
          },
          "presence" = ecspect_shared_50,
        },
        "process" = {
          "fields" = {
            "entity_id" = {},
            "name" = {
              "cardinality" = "scalar",
            },
            "command_line" = {
              "cardinality" = "scalar",
            },
            "executable" = {
              "cardinality" = "scalar",
            },
            "pid" = {
              "cardinality" = "scalar",
            },
            "start" = {
              "date_pair" = true,
            },
            "end" = {
              "date_pair" = true,
            },
            "working_directory" = {
              "cardinality" = "scalar",
            },
            "vpid" = {
              "cardinality" = "scalar",
            },
            "thread.id" = {},
            "hash.md5" = {
              "cardinality" = "scalar",
            },
            "hash.sha1" = {
              "cardinality" = "scalar",
            },
            "hash.sha256" = {
              "cardinality" = "scalar",
            },
            "parent" = {
              "fields" = {
                "entity_id" = {},
                "name" = {
                  "cardinality" = "scalar",
                },
                "command_line" = {
                  "cardinality" = "scalar",
                },
                "executable" = {
                  "cardinality" = "scalar",
                },
                "pid" = {
                  "cardinality" = "scalar",
                },
                "start" = {
                  "date_pair" = true,
                },
                "end" = {
                  "date_pair" = true,
                },
                "working_directory" = {
                  "cardinality" = "scalar",
                },
                "vpid" = {
                  "cardinality" = "scalar",
                },
                "thread.id" = {},
                "hash.md5" = {
                  "cardinality" = "scalar",
                },
                "hash.sha1" = {
                  "cardinality" = "scalar",
                },
                "hash.sha256" = {
                  "cardinality" = "scalar",
                },
                "ecspect.environment.reported_bindings" = ecspect_shared_45,
                "ecspect.environment.capture" = {
                  "cardinality" = "scalar",
                },
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_49,
                "ecspect.identity.thread_layout" = {
                  "cardinality" = "scalar",
                },
                "ecspect.identity.layout" = {
                  "cardinality" = "scalar",
                },
              },
              "any_of" = [
                ["entity_id"],
                ["pid"],
              ],
              "dependent_any_of" = {
                "ecspect.environment.reported_bindings" = [
                  ["ecspect.environment.capture"],
                ],
                "ecspect.environment.capture" = ecspect_shared_54,
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_51,
              },
              "value_variants" = [
                {
                  "field" = "ecspect.identity.thread_layout",
                  "required" = false,
                  "untagged" = {
                    "fields" = {
                      "thread.id" = ecspect_shared_2,
                    },
                  },
                  "cases" = ecspect_shared_11,
                },
              ],
              "variant" = {
                "field" = "ecspect.identity.layout",
                "required" = false,
                "untagged" = {
                  "fields" = {
                    "entity_id" = ecspect_shared_2,
                  },
                },
                "cases" = ecspect_shared_7,
              },
            },
            "env_vars" = ecspect_shared_45,
            "ecspect.environment.native_name_equals_count" = ecspect_shared_49,
            "ecspect.environment.reported_bindings" = ecspect_shared_45,
            "ecspect.environment.capture" = {
              "cardinality" = "scalar",
            },
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_49,
            "ecspect.identity.thread_layout" = {
              "cardinality" = "scalar",
            },
            "ecspect.identity.layout" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["entity_id"],
            ["pid"],
          ],
          "dependent_any_of" = {
            "ecspect.environment.native_name_equals_count" = [
              ["env_vars"],
            ],
            "ecspect.environment.reported_bindings" = [
              ["ecspect.environment.capture"],
            ],
            "ecspect.environment.capture" = ecspect_shared_54,
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_51,
          },
          "value_variants" = [
            {
              "field" = "ecspect.identity.thread_layout",
              "required" = false,
              "untagged" = {
                "fields" = {
                  "thread.id" = ecspect_shared_2,
                },
              },
              "cases" = ecspect_shared_11,
            },
          ],
          "variant" = {
            "field" = "ecspect.identity.layout",
            "required" = false,
            "untagged" = {
              "fields" = {
                "entity_id" = {
                  "cardinality" = "scalar",
                },
              },
            },
            "cases" = ecspect_shared_7,
          },
        },
        "service" = {
          "fields" = {
            "id" = {
              "cardinality" = "scalar",
            },
            "name" = ecspect_shared_10,
            "version" = {
              "cardinality" = "scalar",
            },
          },
          "any_of" = [
            ["id"],
            ["name"],
          ],
        },
        "ecspect.target.job" = {
          "fields" = {
            "command_line" = {
              "cardinality" = "scalar",
            },
            "description" = {
              "cardinality" = "scalar",
            },
            "created_at" = {
              "cardinality" = "scalar",
            },
            "last_run_at" = {
              "cardinality" = "scalar",
            },
            "next_run_at" = {
              "cardinality" = "scalar",
            },
            "run_state" = {
              "cardinality" = "scalar",
            },
          },
        },
        "ecspect.target.startup.start_type" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.startup.run_state" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.startup.run_modes" = {
          "cardinality" = "array",
        },
        "ecspect.target.startup.resource_kind" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.startup.job_ref" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.peripheral_observation" = {
          "fields" = {
            "native_scope" = {
              "allowed_values" = ["target"],
            },
          },
          "cardinality" = "array",
        },
      },
      "dependent_any_of" = {
        "ecspect.target.job" = [
          ["entity.target"],
        ],
      },
      "forbidden" = [
        "ecspect.target.service.source_layout",
        "ecspect.target.query.service_ref",
        "ecspect.target.kernel",
        "ecspect.target.file",
        "ecspect.target.group",
        "ecspect.target.module",
        "ecspect.target.network",
        "ecspect.target.session",
        "ecspect.target.registry",
        "ecspect.target.user_group_permission_link",
        "ecspect.target.target_user_group_permission_link",
        "ecspect.target.module_invocation",
        "ecspect.target.module_parameter",
      ],
      "variant" = {
        "field" = "ecspect.target.startup.resource_kind",
        "required" = false,
        "untagged" = {
          "variant" = reported.variant,
          "one_of" = [
            ["entity.target"],
            ["file"],
            ["process"],
            ["service"],
          ],
          "forbidden" = [
            "ecspect.target.startup.job_ref",
            "ecspect.target.job.run_state_label",
            "ecspect.target.job.unmapped_run_state_code",
            "ecspect.target.job.created_at_text",
            "ecspect.target.job.last_run_at_text",
            "ecspect.target.job.next_run_at_text",
            "ecspect.target.job.type_layout",
            "ecspect.target.job.unmapped_type_code",
            "ecspect.target.job.action_refs",
            "ecspect.target.job.trigger_refs",
            "ecspect.target.job.file_ref",
            "ecspect.target.job.creator_user_ref",
          ],
          "fields" = c.fields {
            selectors = reported.selector_fields,
            local = {
            "entity.target" = {
              "cardinality" = "scalar_or_array",
              "fields" = ecspect_shared_17,
              "variant" = {
                "field" = "ecspect.context.role",
                "required" = false,
                "cases" = {
                  "classification_policy" = ecspect_shared_8,
                  "file_entity" = ecspect_shared_8,
                  "signature_developer" = ecspect_shared_8,
                  "certificate_identity" = ecspect_shared_8,
                  "credential" = ecspect_shared_8,
                  "scheduled_job" = ecspect_shared_8,
                  "network_interface" = {
                    "fields" = {
                      "id" = ecspect_shared_2,
                      "name" = {},
                      "sub_type" = {},
                      "raw.uid_numeric" = ecspect_shared_23,
                      "ecspect.network_interface.mac" = ecspect_shared_2,
                      "ecspect.network_interface.namespace" = ecspect_shared_2,
                      "ecspect.network_interface.subnet_prefix" = ecspect_shared_2,
                      "ecspect.network_interface.subnet_prefix_decimal" = ecspect_shared_13,
                      "ecspect.network_interface.source" = ecspect_shared_10,
                      "ecspect.network_interface.open_ports" = {
                        "cardinality" = "array",
                        "fields" = {
                          "port" = ecspect_shared_39,
                          "protocol_name" = ecspect_shared_2,
                          "protocol_num" = ecspect_shared_2,
                          "protocol_num_decimal" = ecspect_shared_13,
                        },
                        "not_together" = ecspect_shared_52,
                      },
                      "ecspect.network_interface.source.uid_ref" = ecspect_shared_2,
                      "ecspect.network_interface.source.name_ref" = ecspect_shared_2,
                      "ecspect.network_interface.source.type_kind_ref" = ecspect_shared_2,
                      "ecspect.network_interface.source.type_label_ref" = ecspect_shared_2,
                      "ecspect.network_interface.source.type_unmapped_code" = ecspect_shared_6,
                      "ecspect.network_interface.source.hostname_ref" = ecspect_shared_2,
                      "ecspect.network_interface.source.ip_ref" = ecspect_shared_2,
                    },
                    "any_of" = ecspect_shared_21,
                    "dependent_any_of" = ecspect_shared_44,
                    "not_together" = ecspect_shared_16,
                    "forbidden" = ecspect_shared_20,
                    "dependent_values" = ecspect_shared_18,
                  },
                  "peripheral" = {
                    "fields" = {
                      "id" = ecspect_shared_2,
                      "name" = ecspect_shared_10,
                      "raw.uid_numeric" = ecspect_shared_23,
                    },
                    "dependent_any_of" = ecspect_shared_43,
                    "forbidden" = ecspect_shared_12,
                  },
                  "iam_role" = ecspect_shared_3,
                  "resource" = ecspect_shared_3,
                  "session" = ecspect_shared_3,
                  "query_info" = ecspect_shared_3,
                  "sensor" = ecspect_shared_3,
                  "ai_model" = ecspect_shared_3,
                  "ai_agent" = ecspect_shared_3,
                  "databucket" = ecspect_shared_3,
                  "database" = ecspect_shared_3,
                  "data_table" = ecspect_shared_3,
                  "scim_resource" = ecspect_shared_3,
                  "sso_resource" = ecspect_shared_3,
                  "security_control_scan" = ecspect_shared_3,
                  "script" = {
                    "fields" = {
                      "id" = ecspect_shared_2,
                      "name" = ecspect_shared_2,
                      "sub_type" = ecspect_shared_14,
                    },
                    "forbidden" = ecspect_shared_4,
                  },
                },
              },
              "presence" = ecspect_shared_53,
            },
            "file" = {
              "cardinality" = "scalar_or_array",
              "fields" = ecspect_shared_1,
              "variant" = {
                "field" = "ecspect.context.role",
                "required" = false,
                "cases" = {
                  "malware_path" = ecspect_shared_5,
                  "infected_file" = {},
                  "file_fingerprint" = ecspect_shared_5,
                  "certificate_fingerprint" = ecspect_shared_5,
                  "source_file" = {},
                  "related_file" = {},
                },
                "untagged" = ecspect_shared_5,
              },
              "presence" = ecspect_shared_50,
            },
            "process" = {},
            "service" = {},
          },
          },
        },
        "cases" = {
          "job" = {
            "variant" = reported.variant,
            "fields" = c.fields {
              selectors = reported.selector_fields,
              local = {
              "ecspect.target.startup.job_ref" = ecspect_shared_10,
            },
            },
            "forbidden" = ["ecspect.target.job"],
          },
        },
      },
    },
  },
  "record_references" = {
    "startup_job" = {
      "source" = "ecspect.target.startup.job_ref",
      "target" = {
        "root" = "entity.target",
        "variant" = "scheduled_job",
      },
    },
  },
}

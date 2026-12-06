let ecspect_shared_36 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={},"trusted"={},"valid"={}},"forbidden"=["ecspect.details","ecspect.digest"]},"cases"={"digital_signature"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={"date_pair"=true},"trusted"={},"valid"={},"ecspect.details"={"cardinality"="scalar","required"=true,"fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"serialization"={"cardinality"="scalar"},"serialization_label"={"cardinality"="scalar"},"unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"assessment"={"cardinality"="scalar"},"assessment_label"={"cardinality"="scalar"},"unmapped_assessment_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"one_of"=[["algorithm"],["unmapped_algorithm_code"]],"not_together"=[["serialization","unmapped_serialization_code"],["assessment","unmapped_assessment_code"]]},"ecspect.digest.context"={"cardinality"="scalar"},"ecspect.digest"={"cardinality"="scalar","fields"={"value_ref"={"cardinality"="scalar"}}}},"variant"={"field"="ecspect.digest.context","required"=false,"untagged"={},"cases"={"message_digest"={"fields"={"digest_algorithm"={"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128"]},"ecspect.digest.algorithm_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,18,19,20,99]},"ecspect.digest.encoding"={"cardinality"="scalar"},"ecspect.digest.encoding_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.serialization"={"cardinality"="scalar"},"ecspect.digest.serialization_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.value_ref"={"cardinality"="scalar","required"=true}},"one_of"=[["digest_algorithm"],["ecspect.digest.unmapped_algorithm_code"]],"not_together"=[["ecspect.digest.encoding","ecspect.digest.unmapped_encoding_code"],["ecspect.digest.serialization","ecspect.digest.unmapped_serialization_code"]]}}},"dependent_any_of"={"ecspect.digest"=[["ecspect.digest.context"]]}}}}} in
let ecspect_shared_37 = {"cardinality"="scalar_or_array","fields"={"alternative_names"={},"issuer.common_name"={},"issuer.country"={},"issuer.distinguished_name"={},"issuer.locality"={},"issuer.organization"={},"issuer.organizational_unit"={},"issuer.state_or_province"={},"not_after"={},"not_before"={},"public_key_algorithm"={},"public_key_curve"={},"public_key_exponent"={},"public_key_size"={},"serial_number"={"lexical"="x509_serial"},"signature_algorithm"={},"subject.common_name"={},"subject.country"={},"subject.distinguished_name"={},"subject.locality"={},"subject.organization"={},"subject.organizational_unit"={},"subject.state_or_province"={},"version_number"={},"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"forbidden"=["ecspect.details","ecspect.san"]},"cases"={"digital_certificate"={"fields"={"issuer.distinguished_name"={"required"=true,"cardinality"="scalar"},"serial_number"={"cardinality"="scalar"},"subject.distinguished_name"={"cardinality"="scalar"},"version_number"={"cardinality"="scalar"},"not_after"={"date_pair"=true},"ecspect.details"={"cardinality"="scalar"},"ecspect.details.created_time"={"cardinality"="scalar"},"ecspect.details.created_time_dt"={"cardinality"="scalar","lexical"="ocsf_datetime"},"ecspect.details.is_self_signed"={"cardinality"="scalar"},"ecspect.details.unmapped_serial_number"={"cardinality"="scalar"}},"one_of"=[["serial_number"],["ecspect.details.unmapped_serial_number"]],"forbidden"=["ecspect.san"]},"certificate_san"={"fields"={"alternative_names"={"required"=true,"cardinality"="array","min_items"=1,"max_items"=1},"ecspect.san"={"required"=true,"cardinality"="scalar","fields"={"type"={"required"=true,"cardinality"="scalar"}}}},"forbidden"=["ecspect.details"]}}}} in
let ecspect_shared_38 = {"forbidden"=["size","ecspect.kind.unmapped_code","ecspect.kind.specialization","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_39 = [["ecspect.fingerprint.encoding","ecspect.fingerprint.unmapped_encoding_code"],["ecspect.fingerprint.serialization","ecspect.fingerprint.unmapped_serialization_code"],["ecspect.fingerprint.algorithm","ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_40 = {"fields"={"imported_symbol_refs"={"cardinality"="array","required"=true}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_41 = {"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_42 = {"cardinality"="array","fields"={"name"={"flattened_value"="string","required"=true,"cardinality"="scalar","min_length"=0}}} in
let ecspect_shared_43 = {"fields"={"embedded_name"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["internal_name_ref"]} in
let ecspect_shared_44 = {"ecspect.fingerprint.unmapped_algorithm_code"=[["ecspect.fingerprint.unmapped_value"]],"ecspect.fingerprint.unmapped_value"=[["ecspect.fingerprint.unmapped_algorithm_code"]]} in
let ecspect_shared_45 = {"fields"={"name"={"flattened_value"="string","cardinality"="scalar","required"=true,"min_length"=0}}} in
let ecspect_shared_46 = {"fields"={"reported_version"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["version_ref"]} in
let ecspect_shared_47 = {"field"="ecspect.fingerprint.algorithm","equals"="quickxorhash","any_of"=[["hash.quickxorhash"]]} in
let ecspect_shared_48 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_224","any_of"=[["hash.sha512_224"]]} in
let ecspect_shared_49 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_256","any_of"=[["hash.sha512_256"]]} in
let ecspect_shared_50 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_224","any_of"=[["hash.sha3_224"]]} in
let ecspect_shared_51 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_256","any_of"=[["hash.sha3_256"]]} in
let ecspect_shared_52 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_384","any_of"=[["hash.sha3_384"]]} in
let ecspect_shared_53 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_512","any_of"=[["hash.sha3_512"]]} in
let ecspect_shared_54 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_128","any_of"=[["hash.xxh3_128"]]} in
let ecspect_shared_55 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_64","any_of"=[["hash.xxh3_64"]]} in
let ecspect_shared_56 = {"field"="ecspect.fingerprint.algorithm","equals"="sha224","any_of"=[["hash.sha224"]]} in
let ecspect_shared_57 = {"field"="ecspect.fingerprint.algorithm","equals"="sha256","any_of"=[["hash.sha256"]]} in
let ecspect_shared_58 = {"field"="ecspect.fingerprint.algorithm","equals"="sha384","any_of"=[["hash.sha384"]]} in
let ecspect_shared_59 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512","any_of"=[["hash.sha512"]]} in
let ecspect_shared_60 = {"field"="ecspect.fingerprint.algorithm","equals"="ssdeep","any_of"=[["hash.ssdeep"]]} in
let ecspect_shared_61 = [["ecspect.fingerprint.algorithm"],["ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_62 = {"field"="ecspect.fingerprint.algorithm","equals"="sha1","any_of"=[["hash.sha1"]]} in
let ecspect_shared_63 = {"field"="ecspect.fingerprint.algorithm","equals"="tlsh","any_of"=[["hash.tlsh"]]} in
let ecspect_shared_64 = {"field"="ecspect.fingerprint.algorithm","equals"="md5","any_of"=[["hash.md5"]]} in
let ecspect_shared_65 = [["algorithm","unmapped_algorithm_code"],["key_length","key_length_decimal"]] in
let ecspect_shared_66 = ["file","dir","char_device","block_device","socket","fifo","symlink"] in
let ecspect_shared_0 = {"name"={"cardinality"="scalar","required"=true},"type"={"cardinality"="scalar","allowed_values"=ecspect_shared_66},"path"={"cardinality"="scalar"},"extension"={"cardinality"="scalar"},"size"={"cardinality"="scalar"},"accessed"={"date_pair"=true},"created"={"date_pair"=true},"mtime"={"date_pair"=true},"mime_type"={"cardinality"="scalar"},"directory"={"cardinality"="scalar"},"owner"={"cardinality"="scalar"},"uid"={"cardinality"="scalar"},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"attributes"={"cardinality"="array"},"ecspect.details"={"cardinality"="scalar","fields"={"is_deleted"={"cardinality"="scalar"},"is_public"={"cardinality"="scalar"},"security_descriptor"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"attribute_mask"={"cardinality"="scalar"},"storage_class"={"cardinality"="scalar"},"volume"={"cardinality"="scalar"},"attribute_mask_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["attribute_mask","attribute_mask_decimal"]]},"ecspect.confidentiality"={"cardinality"="scalar","fields"={"level"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["level","unmapped_code"]]},"ecspect.drive"={"cardinality"="scalar","fields"={"kind"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["kind","unmapped_code"]]},"ecspect.encryption"={"cardinality"="scalar","fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"key_length"={"cardinality"="scalar"},"key_uid"={"cardinality"="scalar"},"encryption_type"={"cardinality"="scalar"},"key_length_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=ecspect_shared_65},"ecspect.tags"={"cardinality"="array","fields"={"key"={"cardinality"="scalar","required"=true},"value"={"cardinality"="scalar"},"values"={"cardinality"="array"}},"any_of"=[["value"],["values"]]},"ecspect.attribute_observation.reported"={"cardinality"="array"},"origin_url"={"cardinality"="scalar"},"origin_referrer_url"={"cardinality"="scalar"},"ecspect.download"={"cardinality"="scalar"},"ecspect.download.reported"={"cardinality"="scalar","allowed_values"=[true]},"ecspect.download.kind"={"cardinality"="scalar"},"ecspect.download.label"={"cardinality"="scalar"},"ecspect.download.unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"code_signature"=ecspect_shared_36,"x509"=ecspect_shared_37,"ecspect.download.source_endpoint_ref"={"cardinality"="scalar"}} in
let ecspect_shared_1 = ecspect_shared_36 in
let ecspect_shared_2 = ecspect_shared_37 in
let ecspect_shared_3 = {"field"="type","required"=false,"cases"={"file"={"forbidden"=["ecspect.kind.unmapped_code","ecspect.details.reported_data_bytes"]},"dir"=ecspect_shared_38,"symlink"=ecspect_shared_38,"char_device"=ecspect_shared_38,"block_device"=ecspect_shared_38,"socket"=ecspect_shared_38,"fifo"=ecspect_shared_38},"untagged"={"fields"={"ecspect.kind.unmapped_code"={"cardinality"="scalar","required"=true,"allowed_values"=[0,99]}},"forbidden"=["size","ecspect.kind.specialization"]}} in
let ecspect_shared_4 = {"fields"={"ecspect.fingerprint"={"cardinality"="scalar"},"ecspect.fingerprint.algorithm"={"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128"]},"ecspect.fingerprint.algorithm_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,18,19,20,99]},"ecspect.fingerprint.unmapped_value"={"cardinality"="scalar"},"ecspect.fingerprint.encoding"={"cardinality"="scalar"},"ecspect.fingerprint.encoding_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.fingerprint.serialization"={"cardinality"="scalar"},"ecspect.fingerprint.serialization_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"hash.sha512"={"cardinality"="scalar"},"hash.ssdeep"={"cardinality"="scalar"},"hash.tlsh"={"cardinality"="scalar"},"hash.quickxorhash"={"cardinality"="scalar"},"hash.sha224"={"cardinality"="scalar"},"hash.sha384"={"cardinality"="scalar"},"hash.sha512_224"={"cardinality"="scalar"},"hash.sha512_256"={"cardinality"="scalar"},"hash.sha3_224"={"cardinality"="scalar"},"hash.sha3_256"={"cardinality"="scalar"},"hash.sha3_384"={"cardinality"="scalar"},"hash.sha3_512"={"cardinality"="scalar"},"hash.xxh3_64"={"cardinality"="scalar"},"hash.xxh3_128"={"cardinality"="scalar"}},"not_together"=ecspect_shared_39,"forbidden"=["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","hash.cdhash","x509","pe.imphash","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"],"one_of"=[["hash.md5"],["hash.sha1"],["hash.sha256"],["hash.sha512"],["hash.ssdeep"],["hash.tlsh"],["hash.quickxorhash"],["hash.sha224"],["hash.sha384"],["hash.sha512_224"],["hash.sha512_256"],["hash.sha3_224"],["hash.sha3_256"],["hash.sha3_384"],["hash.sha3_512"],["hash.xxh3_64"],["hash.xxh3_128"],["ecspect.fingerprint.unmapped_value"]],"any_of"=ecspect_shared_61,"dependent_values"=[ecspect_shared_64,ecspect_shared_62,ecspect_shared_57,ecspect_shared_59,ecspect_shared_60,ecspect_shared_63,ecspect_shared_47,ecspect_shared_56,ecspect_shared_58,ecspect_shared_48,ecspect_shared_49,ecspect_shared_50,ecspect_shared_51,ecspect_shared_52,ecspect_shared_53,ecspect_shared_55,ecspect_shared_54],"dependent_any_of"=ecspect_shared_44} in
let ecspect_shared_5 = {"cardinality"="scalar"} in
let ecspect_shared_6 = {"ecspect.context.role"={"cardinality"="scalar"},"pe.imports"=ecspect_shared_45,"elf.imports"=ecspect_shared_45,"macho.imports"=ecspect_shared_45,"pe.original_file_name"={"cardinality"="scalar","min_length"=0},"pe.file_version"={"cardinality"="scalar","min_length"=0},"ecspect.binary_observation"={"cardinality"="scalar","fields"={"import_format"={"cardinality"="scalar"},"imported_symbol_refs"={"cardinality"="array"},"internal_name_ref"={"cardinality"="scalar"},"version_ref"={"cardinality"="scalar"},"embedded_name"={"cardinality"="scalar","min_length"=0},"reported_version"={"cardinality"="scalar","min_length"=0},"embedded_name_kind"={"cardinality"="scalar"},"version_kind"={"cardinality"="scalar"},"other_import_kind"={"cardinality"="scalar"},"other_imports"={"cardinality"="array","min_length"=0}},"variant"={"field"="import_format","required"=false,"cases"={"pe"=ecspect_shared_40,"elf"=ecspect_shared_40,"macho"=ecspect_shared_40,"pe_go"=ecspect_shared_41,"elf_go"=ecspect_shared_41,"macho_go"=ecspect_shared_41,"other"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["non_native"]}},"forbidden"=["imported_symbol_refs"]},"unresolved"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["unresolved"]}},"forbidden"=["imported_symbol_refs"]},"mixed"={"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}}}},"untagged"={"forbidden"=["imported_symbol_refs","other_imports","other_import_kind"]}},"value_variants"=[{"field"="embedded_name_kind","required"=false,"cases"={"windows_internal_name"=ecspect_shared_43,"non_pe"=ecspect_shared_43,"unresolved"=ecspect_shared_43},"untagged"={"forbidden"=["embedded_name"]}},{"field"="version_kind","required"=false,"cases"={"non_pe"=ecspect_shared_46,"unresolved"=ecspect_shared_46},"untagged"={"forbidden"=["reported_version"]}}],"dependent_any_of"={"other_imports"=[["other_import_kind"]],"other_import_kind"=[["other_imports"]]}},"pe.go_imports"=ecspect_shared_42,"elf.go_imports"=ecspect_shared_42,"macho.go_imports"=ecspect_shared_42} in
let ecspect_shared_7 = [ecspect_shared_64,ecspect_shared_62,ecspect_shared_57,ecspect_shared_59,ecspect_shared_60,ecspect_shared_63,ecspect_shared_47,ecspect_shared_56,ecspect_shared_58,ecspect_shared_48,ecspect_shared_49,ecspect_shared_50,ecspect_shared_51,ecspect_shared_52,ecspect_shared_53,ecspect_shared_55,ecspect_shared_54,{"field"="ecspect.fingerprint.algorithm","equals"="imphash","any_of"=[["pe.imphash"]]}] in
let ecspect_shared_8 = {"cardinality"="scalar","allowed_values"=[0,99]} in
let ecspect_shared_9 = {"ecspect.attribute_observation.reported"=[["attributes"]],"ecspect.download"=[["ecspect.download.reported","origin_url"],["ecspect.download.reported","ecspect.download.kind"],["ecspect.download.reported","ecspect.download.unmapped_code"],["ecspect.download.reported","ecspect.download.source_endpoint_ref"]]} in
let ecspect_shared_10 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_11 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar","allowed_values"=["sensor","classification_policy","file_entity","signature_developer","certificate_identity","credential","scheduled_job","session","ai_model","ai_agent","network_interface","peripheral","resource","databucket","database","data_table","iam_role","query_info","scim_resource","sso_resource","security_control_scan","script","observable_advisory","observable_endpoint","token"]}}} in
let ecspect_shared_12 = ["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","ecspect.fingerprint","x509","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"] in
let ecspect_shared_13 = ["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","hash.cdhash","x509","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"] in
let ecspect_shared_14 = [["hash.md5"],["hash.sha1"],["hash.sha256"],["hash.sha512"],["hash.ssdeep"],["hash.tlsh"],["hash.quickxorhash"],["hash.sha224"],["hash.sha384"],["hash.sha512_224"],["hash.sha512_256"],["hash.sha3_224"],["hash.sha3_256"],["hash.sha3_384"],["hash.sha3_512"],["hash.xxh3_64"],["hash.xxh3_128"],["pe.imphash"],["ecspect.fingerprint.unmapped_value"]] in
let ecspect_shared_15 = {"fields"={"ecspect.group"={"cardinality"="scalar","fields"={"privilege_layout"={"cardinality"="scalar","allowed_values"=["empty","native_user","native_target_user","native_effective_user","native_service","native_origin_service","native_target_service"]}},"forbidden"=["primary_subject_ref","type_ref"]}}} in
let ecspect_shared_16 = {"cardinality"="scalar","lexical"="integer_decimal"} in
let ecspect_shared_17 = ecspect_shared_44 in
let ecspect_shared_18 = ecspect_shared_39 in
let ecspect_shared_19 = ecspect_shared_65 in
let ecspect_shared_20 = {"cardinality"="array"} in
let ecspect_shared_21 = {"cardinality"="scalar","allowed_values"=[true]} in
let ecspect_shared_22 = ecspect_shared_61 in
let ecspect_shared_23 = {"fields"={},"forbidden"=["ecspect.classification","ecspect.fingerprint","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"]} in
let ecspect_shared_24 = [["ecspect.download.kind","ecspect.download.unmapped_code"]] in
let ecspect_shared_25 = [["value"],["values"]] in
let ecspect_shared_26 = [["attribute_mask","attribute_mask_decimal"]] in
let ecspect_shared_27 = {"forbidden"=["pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_28 = ["ecspect.target.service.source_layout","ecspect.target.query.service_ref","ecspect.target.kernel","ecspect.target.group","ecspect.target.job","ecspect.target.module","ecspect.target.network","ecspect.target.session","ecspect.target.startup","ecspect.target.registry","ecspect.target.user_group_permission_link","ecspect.target.target_user_group_permission_link","ecspect.target.module_invocation","ecspect.target.module_parameter"] in
let ecspect_shared_29 = ["ecspect.fingerprint","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"] in
let ecspect_shared_30 = {"fields"={"native_scope"={"allowed_values"=["target"]}},"cardinality"="array"} in
let ecspect_shared_31 = [["level","unmapped_code"]] in
let ecspect_shared_32 = [["kind","unmapped_code"]] in
let ecspect_shared_33 = {"cardinality"="scalar","allowed_values"=[0,19,20,99]} in
let ecspect_shared_34 = {"untagged"=true,"max_occurrences"=1,"cases"=["source_file"]} in
let ecspect_shared_35 = ["ecspect.fingerprint","ecspect.classification","ecspect.classification_sources"] in
# Complete source subject bodies, with original component ownership.
{
  "file" = (
# evidence selection / file: complete local source facts and their owned rules.
{
  "cases" = {
    "file" = {
      "fields" = {
        "entity.target" = ecspect_shared_11,
        "group" = ecspect_shared_15,
        "file" = {
          "required" = true,
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_6,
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
                "type" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "allowed_values" = ["file", "dir", "symlink"],
                },
              },
              "forbidden" = ["ecspect.fingerprint"],
              "variant" = {
                "field" = "type",
                "required" = false,
                "cases" = {
                  "file" = {},
                  "dir" = ecspect_shared_27,
                  "symlink" = ecspect_shared_27,
                },
              },
            },
            "cases" = {
              "malware_path" = {
                "fields" = {
                  "path" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_12,
              },
              "infected_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
              "file_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_algorithm_code" = ecspect_shared_33,
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_8,
                  "ecspect.fingerprint.serialization" = ecspect_shared_5,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_8,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "hash.sha512" = ecspect_shared_5,
                  "hash.ssdeep" = ecspect_shared_5,
                  "hash.tlsh" = ecspect_shared_5,
                  "hash.quickxorhash" = ecspect_shared_5,
                  "hash.sha224" = ecspect_shared_5,
                  "hash.sha384" = ecspect_shared_5,
                  "hash.sha512_224" = ecspect_shared_5,
                  "hash.sha512_256" = ecspect_shared_5,
                  "hash.sha3_224" = ecspect_shared_5,
                  "hash.sha3_256" = ecspect_shared_5,
                  "hash.sha3_384" = ecspect_shared_5,
                  "hash.sha3_512" = ecspect_shared_5,
                  "hash.xxh3_64" = ecspect_shared_5,
                  "hash.xxh3_128" = ecspect_shared_5,
                  "pe.imphash" = ecspect_shared_5,
                },
                "not_together" = ecspect_shared_18,
                "forbidden" = ecspect_shared_13,
                "one_of" = ecspect_shared_14,
                "any_of" = ecspect_shared_22,
                "dependent_values" = ecspect_shared_7,
                "dependent_any_of" = ecspect_shared_17,
              },
              "certificate_fingerprint" = ecspect_shared_4,
              "source_file" = {
                "fields" = {
                  "name" = ecspect_shared_10,
                  "type" = {
                    "cardinality" = "scalar",
                    "allowed_values" = ecspect_shared_66,
                    "required" = true,
                  },
                  "path" = ecspect_shared_5,
                  "extension" = ecspect_shared_5,
                  "size" = ecspect_shared_5,
                  "accessed" = {
                    "date_pair" = true,
                  },
                  "created" = {
                    "date_pair" = true,
                  },
                  "mtime" = {
                    "date_pair" = true,
                  },
                  "mime_type" = ecspect_shared_5,
                  "directory" = ecspect_shared_5,
                  "owner" = ecspect_shared_5,
                  "uid" = ecspect_shared_5,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "attributes" = ecspect_shared_20,
                  "ecspect.details" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "is_deleted" = ecspect_shared_5,
                      "is_public" = ecspect_shared_5,
                      "security_descriptor" = ecspect_shared_5,
                      "description" = ecspect_shared_5,
                      "attribute_mask" = ecspect_shared_5,
                      "storage_class" = ecspect_shared_5,
                      "volume" = ecspect_shared_5,
                      "attribute_mask_decimal" = ecspect_shared_16,
                    },
                    "not_together" = ecspect_shared_26,
                  },
                  "ecspect.confidentiality" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "level" = ecspect_shared_5,
                      "label" = ecspect_shared_5,
                      "unmapped_code" = ecspect_shared_8,
                    },
                    "not_together" = ecspect_shared_31,
                  },
                  "ecspect.drive" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "kind" = ecspect_shared_5,
                      "label" = ecspect_shared_5,
                      "unmapped_code" = ecspect_shared_8,
                    },
                    "not_together" = ecspect_shared_32,
                  },
                  "ecspect.encryption" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "algorithm" = ecspect_shared_5,
                      "algorithm_label" = ecspect_shared_5,
                      "unmapped_algorithm_code" = ecspect_shared_8,
                      "key_length" = ecspect_shared_5,
                      "key_uid" = ecspect_shared_5,
                      "encryption_type" = ecspect_shared_5,
                      "key_length_decimal" = ecspect_shared_16,
                    },
                    "not_together" = ecspect_shared_19,
                  },
                  "ecspect.tags" = {
                    "cardinality" = "array",
                    "fields" = {
                      "key" = ecspect_shared_10,
                      "value" = ecspect_shared_5,
                      "values" = ecspect_shared_20,
                    },
                    "any_of" = ecspect_shared_25,
                  },
                  "ecspect.attribute_observation.reported" = ecspect_shared_20,
                  "origin_url" = ecspect_shared_5,
                  "origin_referrer_url" = ecspect_shared_5,
                  "ecspect.download" = ecspect_shared_5,
                  "ecspect.download.reported" = ecspect_shared_21,
                  "ecspect.download.kind" = ecspect_shared_5,
                  "ecspect.download.label" = ecspect_shared_5,
                  "ecspect.download.unmapped_code" = ecspect_shared_8,
                  "code_signature" = ecspect_shared_1,
                  "x509" = ecspect_shared_2,
                  "ecspect.download.source_endpoint_ref" = ecspect_shared_5,
                },
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
              "related_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
            },
          },
          "presence" = ecspect_shared_34,
        },
        "ecspect.target.file.confidentiality" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.is_public" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.is_deleted" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.security_descriptor" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.peripheral_observation" = ecspect_shared_30,
      },
      "forbidden" = ecspect_shared_28,
    },
  },
}

  ),
  "folder" = (
# evidence selection / folder: complete local source facts and their owned rules.
{
  "cases" = {
    "folder" = {
      "fields" = {
        "entity.target" = ecspect_shared_11,
        "group" = ecspect_shared_15,
        "file" = {
          "required" = true,
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_6,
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
                "type" = {
                  "cardinality" = "scalar",
                  "required" = true,
                  "allowed_values" = ["dir"],
                },
              },
              "forbidden" = ecspect_shared_29,
            },
            "cases" = {
              "malware_path" = {
                "fields" = {
                  "path" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_12,
              },
              "infected_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
              "file_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_algorithm_code" = ecspect_shared_33,
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_8,
                  "ecspect.fingerprint.serialization" = ecspect_shared_5,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_8,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "hash.sha512" = ecspect_shared_5,
                  "hash.ssdeep" = ecspect_shared_5,
                  "hash.tlsh" = ecspect_shared_5,
                  "hash.quickxorhash" = ecspect_shared_5,
                  "hash.sha224" = ecspect_shared_5,
                  "hash.sha384" = ecspect_shared_5,
                  "hash.sha512_224" = ecspect_shared_5,
                  "hash.sha512_256" = ecspect_shared_5,
                  "hash.sha3_224" = ecspect_shared_5,
                  "hash.sha3_256" = ecspect_shared_5,
                  "hash.sha3_384" = ecspect_shared_5,
                  "hash.sha3_512" = ecspect_shared_5,
                  "hash.xxh3_64" = ecspect_shared_5,
                  "hash.xxh3_128" = ecspect_shared_5,
                  "pe.imphash" = ecspect_shared_5,
                },
                "not_together" = ecspect_shared_18,
                "forbidden" = ecspect_shared_13,
                "one_of" = ecspect_shared_14,
                "any_of" = ecspect_shared_22,
                "dependent_values" = ecspect_shared_7,
                "dependent_any_of" = ecspect_shared_17,
              },
              "certificate_fingerprint" = ecspect_shared_4,
              "source_file" = {
                "fields" = {
                  "name" = ecspect_shared_10,
                  "type" = {
                    "cardinality" = "scalar",
                    "allowed_values" = ["dir"],
                    "required" = true,
                  },
                  "path" = ecspect_shared_5,
                  "extension" = ecspect_shared_5,
                  "size" = ecspect_shared_5,
                  "accessed" = {
                    "date_pair" = true,
                  },
                  "created" = {
                    "date_pair" = true,
                  },
                  "mtime" = {
                    "date_pair" = true,
                  },
                  "mime_type" = ecspect_shared_5,
                  "directory" = ecspect_shared_5,
                  "owner" = ecspect_shared_5,
                  "uid" = ecspect_shared_5,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "attributes" = ecspect_shared_20,
                  "ecspect.details" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "is_deleted" = ecspect_shared_5,
                      "is_public" = ecspect_shared_5,
                      "security_descriptor" = ecspect_shared_5,
                      "description" = ecspect_shared_5,
                      "attribute_mask" = ecspect_shared_5,
                      "storage_class" = ecspect_shared_5,
                      "volume" = ecspect_shared_5,
                      "attribute_mask_decimal" = ecspect_shared_16,
                    },
                    "not_together" = ecspect_shared_26,
                  },
                  "ecspect.confidentiality" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "level" = ecspect_shared_5,
                      "label" = ecspect_shared_5,
                      "unmapped_code" = ecspect_shared_8,
                    },
                    "not_together" = ecspect_shared_31,
                  },
                  "ecspect.drive" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "kind" = ecspect_shared_5,
                      "label" = ecspect_shared_5,
                      "unmapped_code" = ecspect_shared_8,
                    },
                    "not_together" = ecspect_shared_32,
                  },
                  "ecspect.encryption" = {
                    "cardinality" = "scalar",
                    "fields" = {
                      "algorithm" = ecspect_shared_5,
                      "algorithm_label" = ecspect_shared_5,
                      "unmapped_algorithm_code" = ecspect_shared_8,
                      "key_length" = ecspect_shared_5,
                      "key_uid" = ecspect_shared_5,
                      "encryption_type" = ecspect_shared_5,
                      "key_length_decimal" = ecspect_shared_16,
                    },
                    "not_together" = ecspect_shared_19,
                  },
                  "ecspect.tags" = {
                    "cardinality" = "array",
                    "fields" = {
                      "key" = ecspect_shared_10,
                      "value" = ecspect_shared_5,
                      "values" = ecspect_shared_20,
                    },
                    "any_of" = ecspect_shared_25,
                  },
                  "ecspect.attribute_observation.reported" = ecspect_shared_20,
                  "origin_url" = ecspect_shared_5,
                  "origin_referrer_url" = ecspect_shared_5,
                  "ecspect.download" = ecspect_shared_5,
                  "ecspect.download.reported" = ecspect_shared_21,
                  "ecspect.download.kind" = ecspect_shared_5,
                  "ecspect.download.label" = ecspect_shared_5,
                  "ecspect.download.unmapped_code" = ecspect_shared_8,
                  "code_signature" = ecspect_shared_1,
                  "x509" = ecspect_shared_2,
                  "ecspect.download.source_endpoint_ref" = ecspect_shared_5,
                },
                "variant" = {
                  "field" = "type",
                  "required" = false,
                  "cases" = {
                    "dir" = {
                      "forbidden" = ["size", "ecspect.kind.unmapped_code"],
                    },
                  },
                  "untagged" = {
                    "fields" = {
                      "ecspect.kind.unmapped_code" = {
                        "cardinality" = "scalar",
                        "required" = true,
                        "allowed_values" = [0, 3, 4, 5, 6, 8, 99],
                      },
                    },
                    "forbidden" = ["size"],
                  },
                },
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ecspect_shared_29,
              },
              "related_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
            },
          },
          "presence" = ecspect_shared_34,
        },
        "ecspect.target.file.confidentiality" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.is_public" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.is_deleted" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.file.security_descriptor" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.peripheral_observation" = ecspect_shared_30,
      },
      "forbidden" = ecspect_shared_28,
    },
  },
}

  ),
  "registry_key" = (
# evidence selection / registry_key: complete local source facts and their owned rules.
{
  "cases" = {
    "registry_key" = {
      "fields" = {
        "entity.target" = ecspect_shared_11,
        "group" = ecspect_shared_15,
        "registry" = {
          "required" = true,
          "fields" = {
            "path" = ecspect_shared_10,
            "key" = {
              "cardinality" = "scalar",
            },
            "hive" = {
              "cardinality" = "scalar",
            },
          },
        },
        "ecspect.target.registry.modified_at" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.registry.is_system" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.registry.security_descriptor" = {
          "cardinality" = "scalar",
        },
        "file" = {
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_6,
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "untagged" = ecspect_shared_23,
            "cases" = {
              "malware_path" = {
                "fields" = {
                  "path" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_12,
              },
              "infected_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
              "file_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_algorithm_code" = ecspect_shared_33,
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_8,
                  "ecspect.fingerprint.serialization" = ecspect_shared_5,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_8,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "hash.sha512" = ecspect_shared_5,
                  "hash.ssdeep" = ecspect_shared_5,
                  "hash.tlsh" = ecspect_shared_5,
                  "hash.quickxorhash" = ecspect_shared_5,
                  "hash.sha224" = ecspect_shared_5,
                  "hash.sha384" = ecspect_shared_5,
                  "hash.sha512_224" = ecspect_shared_5,
                  "hash.sha512_256" = ecspect_shared_5,
                  "hash.sha3_224" = ecspect_shared_5,
                  "hash.sha3_256" = ecspect_shared_5,
                  "hash.sha3_384" = ecspect_shared_5,
                  "hash.sha3_512" = ecspect_shared_5,
                  "hash.xxh3_64" = ecspect_shared_5,
                  "hash.xxh3_128" = ecspect_shared_5,
                  "pe.imphash" = ecspect_shared_5,
                },
                "not_together" = ecspect_shared_18,
                "forbidden" = ecspect_shared_13,
                "one_of" = ecspect_shared_14,
                "any_of" = ecspect_shared_22,
                "dependent_values" = ecspect_shared_7,
                "dependent_any_of" = ecspect_shared_17,
              },
              "certificate_fingerprint" = ecspect_shared_4,
              "source_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ecspect_shared_35,
              },
              "related_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
            },
          },
          "presence" = ecspect_shared_34,
        },
        "ecspect.target.peripheral_observation" = ecspect_shared_30,
      },
      "forbidden" = [
        "ecspect.target.service.source_layout",
        "ecspect.target.query.service_ref",
        "ecspect.target.kernel",
        "ecspect.target.file",
        "ecspect.target.group",
        "ecspect.target.job",
        "ecspect.target.module",
        "ecspect.target.network",
        "ecspect.target.session",
        "ecspect.target.startup",
        "registry.value",
        "registry.data",
        "ecspect.target.user_group_permission_link",
        "ecspect.target.target_user_group_permission_link",
        "ecspect.target.module_invocation",
        "ecspect.target.module_parameter",
      ],
    },
  },
}

  ),
  "registry_value" = (
# evidence selection / registry_value: complete local source facts and their owned rules.
{
  "cases" = {
    "registry_value" = {
      "fields" = {
        "entity.target" = ecspect_shared_11,
        "group" = ecspect_shared_15,
        "registry" = {
          "required" = true,
          "fields" = {
            "path" = ecspect_shared_10,
            "key" = {
              "cardinality" = "scalar",
            },
            "hive" = {
              "cardinality" = "scalar",
            },
            "value" = ecspect_shared_10,
            "data.type" = {
              "cardinality" = "scalar",
            },
            "data.bytes" = {
              "cardinality" = "scalar",
            },
            "data.strings" = {},
          },
        },
        "ecspect.target.registry.modified_at" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.registry.is_system" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.registry.is_default_value" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.registry.security_descriptor" = {
          "cardinality" = "scalar",
        },
        "file" = {
          "cardinality" = "scalar_or_array",
          "fields" = ecspect_shared_6,
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "untagged" = ecspect_shared_23,
            "cases" = {
              "malware_path" = {
                "fields" = {
                  "path" = ecspect_shared_10,
                },
                "forbidden" = ecspect_shared_12,
              },
              "infected_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
              "file_fingerprint" = {
                "fields" = {
                  "ecspect.fingerprint" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm" = ecspect_shared_5,
                  "ecspect.fingerprint.algorithm_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_algorithm_code" = ecspect_shared_33,
                  "ecspect.fingerprint.unmapped_value" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding" = ecspect_shared_5,
                  "ecspect.fingerprint.encoding_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_encoding_code" = ecspect_shared_8,
                  "ecspect.fingerprint.serialization" = ecspect_shared_5,
                  "ecspect.fingerprint.serialization_label" = ecspect_shared_5,
                  "ecspect.fingerprint.unmapped_serialization_code" = ecspect_shared_8,
                  "hash.md5" = ecspect_shared_5,
                  "hash.sha1" = ecspect_shared_5,
                  "hash.sha256" = ecspect_shared_5,
                  "hash.sha512" = ecspect_shared_5,
                  "hash.ssdeep" = ecspect_shared_5,
                  "hash.tlsh" = ecspect_shared_5,
                  "hash.quickxorhash" = ecspect_shared_5,
                  "hash.sha224" = ecspect_shared_5,
                  "hash.sha384" = ecspect_shared_5,
                  "hash.sha512_224" = ecspect_shared_5,
                  "hash.sha512_256" = ecspect_shared_5,
                  "hash.sha3_224" = ecspect_shared_5,
                  "hash.sha3_256" = ecspect_shared_5,
                  "hash.sha3_384" = ecspect_shared_5,
                  "hash.sha3_512" = ecspect_shared_5,
                  "hash.xxh3_64" = ecspect_shared_5,
                  "hash.xxh3_128" = ecspect_shared_5,
                  "pe.imphash" = ecspect_shared_5,
                },
                "not_together" = ecspect_shared_18,
                "forbidden" = ecspect_shared_13,
                "one_of" = ecspect_shared_14,
                "any_of" = ecspect_shared_22,
                "dependent_values" = ecspect_shared_7,
                "dependent_any_of" = ecspect_shared_17,
              },
              "certificate_fingerprint" = ecspect_shared_4,
              "source_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ecspect_shared_35,
              },
              "related_file" = {
                "fields" = ecspect_shared_0,
                "variant" = ecspect_shared_3,
                "dependent_any_of" = ecspect_shared_9,
                "not_together" = ecspect_shared_24,
                "forbidden" = ["ecspect.fingerprint"],
              },
            },
          },
          "presence" = ecspect_shared_34,
        },
        "ecspect.target.peripheral_observation" = ecspect_shared_30,
      },
      "forbidden" = [
        "ecspect.target.service.source_layout",
        "ecspect.target.query.service_ref",
        "ecspect.target.kernel",
        "ecspect.target.file",
        "ecspect.target.group",
        "ecspect.target.job",
        "ecspect.target.module",
        "ecspect.target.network",
        "ecspect.target.session",
        "ecspect.target.startup",
        "ecspect.target.user_group_permission_link",
        "ecspect.target.target_user_group_permission_link",
        "ecspect.target.module_invocation",
        "ecspect.target.module_parameter",
      ],
    },
  },
}

  ),
}

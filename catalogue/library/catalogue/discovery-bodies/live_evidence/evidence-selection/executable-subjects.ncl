let ecspect_shared_13 = {"name"={"cardinality"="scalar","required"=true},"type"={"cardinality"="scalar","allowed_values"=["file","dir","char_device","block_device","socket","fifo","symlink"]},"path"={"cardinality"="scalar"},"extension"={"cardinality"="scalar"},"size"={"cardinality"="scalar"},"accessed"={"date_pair"=true},"created"={"date_pair"=true},"mtime"={"date_pair"=true},"mime_type"={"cardinality"="scalar"},"directory"={"cardinality"="scalar"},"owner"={"cardinality"="scalar"},"uid"={"cardinality"="scalar"},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"attributes"={"cardinality"="array"},"ecspect.details"={"cardinality"="scalar","fields"={"is_deleted"={"cardinality"="scalar"},"is_public"={"cardinality"="scalar"},"security_descriptor"={"cardinality"="scalar"},"description"={"cardinality"="scalar"},"attribute_mask"={"cardinality"="scalar"},"storage_class"={"cardinality"="scalar"},"volume"={"cardinality"="scalar"},"attribute_mask_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["attribute_mask","attribute_mask_decimal"]]},"ecspect.confidentiality"={"cardinality"="scalar","fields"={"level"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["level","unmapped_code"]]},"ecspect.drive"={"cardinality"="scalar","fields"={"kind"={"cardinality"="scalar"},"label"={"cardinality"="scalar"},"unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"not_together"=[["kind","unmapped_code"]]},"ecspect.encryption"={"cardinality"="scalar","fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"key_length"={"cardinality"="scalar"},"key_uid"={"cardinality"="scalar"},"encryption_type"={"cardinality"="scalar"},"key_length_decimal"={"cardinality"="scalar","lexical"="integer_decimal"}},"not_together"=[["algorithm","unmapped_algorithm_code"],["key_length","key_length_decimal"]]},"ecspect.tags"={"cardinality"="array","fields"={"key"={"cardinality"="scalar","required"=true},"value"={"cardinality"="scalar"},"values"={"cardinality"="array"}},"any_of"=[["value"],["values"]]},"ecspect.attribute_observation.reported"={"cardinality"="array"},"origin_url"={"cardinality"="scalar"},"origin_referrer_url"={"cardinality"="scalar"},"ecspect.download"={"cardinality"="scalar"},"ecspect.download.reported"={"cardinality"="scalar","allowed_values"=[true]},"ecspect.download.kind"={"cardinality"="scalar"},"ecspect.download.label"={"cardinality"="scalar"},"ecspect.download.unmapped_code"={"cardinality"="scalar","allowed_values"=[0,99]},"code_signature"={"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={},"trusted"={},"valid"={}},"forbidden"=["ecspect.details","ecspect.digest"]},"cases"={"digital_signature"={"fields"={"digest_algorithm"={},"exists"={},"flags"={},"signing_id"={},"status"={},"subject_name"={},"team_id"={},"thumbprint_sha256"={},"timestamp"={"date_pair"=true},"trusted"={},"valid"={},"ecspect.details"={"cardinality"="scalar","required"=true,"fields"={"algorithm"={"cardinality"="scalar"},"algorithm_label"={"cardinality"="scalar"},"unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,99]},"serialization"={"cardinality"="scalar"},"serialization_label"={"cardinality"="scalar"},"unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"assessment"={"cardinality"="scalar"},"assessment_label"={"cardinality"="scalar"},"unmapped_assessment_code"={"cardinality"="scalar","allowed_values"=[0,99]}},"one_of"=[["algorithm"],["unmapped_algorithm_code"]],"not_together"=[["serialization","unmapped_serialization_code"],["assessment","unmapped_assessment_code"]]},"ecspect.digest.context"={"cardinality"="scalar"},"ecspect.digest"={"cardinality"="scalar","fields"={"value_ref"={"cardinality"="scalar"}}}},"variant"={"field"="ecspect.digest.context","required"=false,"untagged"={},"cases"={"message_digest"={"fields"={"digest_algorithm"={"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128"]},"ecspect.digest.algorithm_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,18,19,20,99]},"ecspect.digest.encoding"={"cardinality"="scalar"},"ecspect.digest.encoding_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.serialization"={"cardinality"="scalar"},"ecspect.digest.serialization_label"={"cardinality"="scalar"},"ecspect.digest.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.digest.value_ref"={"cardinality"="scalar","required"=true}},"one_of"=[["digest_algorithm"],["ecspect.digest.unmapped_algorithm_code"]],"not_together"=[["ecspect.digest.encoding","ecspect.digest.unmapped_encoding_code"],["ecspect.digest.serialization","ecspect.digest.unmapped_serialization_code"]]}}},"dependent_any_of"={"ecspect.digest"=[["ecspect.digest.context"]]}}}}},"x509"={"cardinality"="scalar_or_array","fields"={"alternative_names"={},"issuer.common_name"={},"issuer.country"={},"issuer.distinguished_name"={},"issuer.locality"={},"issuer.organization"={},"issuer.organizational_unit"={},"issuer.state_or_province"={},"not_after"={},"not_before"={},"public_key_algorithm"={},"public_key_curve"={},"public_key_exponent"={},"public_key_size"={},"serial_number"={"lexical"="x509_serial"},"signature_algorithm"={},"subject.common_name"={},"subject.country"={},"subject.distinguished_name"={},"subject.locality"={},"subject.organization"={},"subject.organizational_unit"={},"subject.state_or_province"={},"version_number"={},"ecspect.context.role"={"cardinality"="scalar"}},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"forbidden"=["ecspect.details","ecspect.san"]},"cases"={"digital_certificate"={"fields"={"issuer.distinguished_name"={"required"=true,"cardinality"="scalar"},"serial_number"={"cardinality"="scalar"},"subject.distinguished_name"={"cardinality"="scalar"},"version_number"={"cardinality"="scalar"},"not_after"={"date_pair"=true},"ecspect.details"={"cardinality"="scalar"},"ecspect.details.created_time"={"cardinality"="scalar"},"ecspect.details.created_time_dt"={"cardinality"="scalar","lexical"="ocsf_datetime"},"ecspect.details.is_self_signed"={"cardinality"="scalar"},"ecspect.details.unmapped_serial_number"={"cardinality"="scalar"}},"one_of"=[["serial_number"],["ecspect.details.unmapped_serial_number"]],"forbidden"=["ecspect.san"]},"certificate_san"={"fields"={"alternative_names"={"required"=true,"cardinality"="array","min_items"=1,"max_items"=1},"ecspect.san"={"required"=true,"cardinality"="scalar","fields"={"type"={"required"=true,"cardinality"="scalar"}}}},"forbidden"=["ecspect.details"]}}}},"ecspect.download.source_endpoint_ref"={"cardinality"="scalar"}} in
let ecspect_shared_14 = {"forbidden"=["size","ecspect.kind.unmapped_code","ecspect.kind.specialization","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports"]} in
let ecspect_shared_15 = {"ecspect.attribute_observation.reported"=[["attributes"]],"ecspect.download"=[["ecspect.download.reported","origin_url"],["ecspect.download.reported","ecspect.download.kind"],["ecspect.download.reported","ecspect.download.unmapped_code"],["ecspect.download.reported","ecspect.download.source_endpoint_ref"]]} in
let ecspect_shared_16 = {"fields"={"ecspect.kind.unmapped_code"={"cardinality"="scalar","required"=true,"allowed_values"=[0,99]}},"forbidden"=["size","ecspect.kind.specialization"]} in
let ecspect_shared_17 = [["ecspect.fingerprint.encoding","ecspect.fingerprint.unmapped_encoding_code"],["ecspect.fingerprint.serialization","ecspect.fingerprint.unmapped_serialization_code"],["ecspect.fingerprint.algorithm","ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_18 = {"fields"={"imported_symbol_refs"={"cardinality"="array","required"=true}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_19 = {"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}},"forbidden"=["other_imports","other_import_kind"]} in
let ecspect_shared_20 = {"cardinality"="array","fields"={"name"={"flattened_value"="string","required"=true,"cardinality"="scalar","min_length"=0}}} in
let ecspect_shared_21 = {"fields"={"embedded_name"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["internal_name_ref"]} in
let ecspect_shared_22 = {"ecspect.fingerprint.unmapped_algorithm_code"=[["ecspect.fingerprint.unmapped_value"]],"ecspect.fingerprint.unmapped_value"=[["ecspect.fingerprint.unmapped_algorithm_code"]]} in
let ecspect_shared_23 = {"fields"={"name"={"flattened_value"="string","cardinality"="scalar","required"=true,"min_length"=0}}} in
let ecspect_shared_24 = {"forbidden"=["ecspect.kind.unmapped_code","ecspect.details.reported_data_bytes"]} in
let ecspect_shared_25 = {"fields"={"reported_version"={"required"=true,"cardinality"="scalar","min_length"=0}},"forbidden"=["version_ref"]} in
let ecspect_shared_26 = {"field"="ecspect.fingerprint.algorithm","equals"="quickxorhash","any_of"=[["hash.quickxorhash"]]} in
let ecspect_shared_27 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_224","any_of"=[["hash.sha512_224"]]} in
let ecspect_shared_28 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512_256","any_of"=[["hash.sha512_256"]]} in
let ecspect_shared_29 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_224","any_of"=[["hash.sha3_224"]]} in
let ecspect_shared_30 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_256","any_of"=[["hash.sha3_256"]]} in
let ecspect_shared_31 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_384","any_of"=[["hash.sha3_384"]]} in
let ecspect_shared_32 = {"field"="ecspect.fingerprint.algorithm","equals"="sha3_512","any_of"=[["hash.sha3_512"]]} in
let ecspect_shared_33 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_128","any_of"=[["hash.xxh3_128"]]} in
let ecspect_shared_34 = {"field"="ecspect.fingerprint.algorithm","equals"="xxh3_64","any_of"=[["hash.xxh3_64"]]} in
let ecspect_shared_35 = {"field"="ecspect.fingerprint.algorithm","equals"="sha224","any_of"=[["hash.sha224"]]} in
let ecspect_shared_36 = {"field"="ecspect.fingerprint.algorithm","equals"="sha256","any_of"=[["hash.sha256"]]} in
let ecspect_shared_37 = {"field"="ecspect.fingerprint.algorithm","equals"="sha384","any_of"=[["hash.sha384"]]} in
let ecspect_shared_38 = {"field"="ecspect.fingerprint.algorithm","equals"="sha512","any_of"=[["hash.sha512"]]} in
let ecspect_shared_39 = {"field"="ecspect.fingerprint.algorithm","equals"="ssdeep","any_of"=[["hash.ssdeep"]]} in
let ecspect_shared_40 = [["ecspect.fingerprint.algorithm"],["ecspect.fingerprint.unmapped_algorithm_code"]] in
let ecspect_shared_41 = {"field"="ecspect.fingerprint.algorithm","equals"="sha1","any_of"=[["hash.sha1"]]} in
let ecspect_shared_42 = {"field"="ecspect.fingerprint.algorithm","equals"="tlsh","any_of"=[["hash.tlsh"]]} in
let ecspect_shared_43 = {"field"="ecspect.fingerprint.algorithm","equals"="md5","any_of"=[["hash.md5"]]} in
let ecspect_shared_0 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar"},"pe.imports"=ecspect_shared_23,"elf.imports"=ecspect_shared_23,"macho.imports"=ecspect_shared_23,"pe.original_file_name"={"cardinality"="scalar","min_length"=0},"pe.file_version"={"cardinality"="scalar","min_length"=0},"ecspect.binary_observation"={"cardinality"="scalar","fields"={"import_format"={"cardinality"="scalar"},"imported_symbol_refs"={"cardinality"="array"},"internal_name_ref"={"cardinality"="scalar"},"version_ref"={"cardinality"="scalar"},"embedded_name"={"cardinality"="scalar","min_length"=0},"reported_version"={"cardinality"="scalar","min_length"=0},"embedded_name_kind"={"cardinality"="scalar"},"version_kind"={"cardinality"="scalar"},"other_import_kind"={"cardinality"="scalar"},"other_imports"={"cardinality"="array","min_length"=0}},"variant"={"field"="import_format","required"=false,"cases"={"pe"=ecspect_shared_18,"elf"=ecspect_shared_18,"macho"=ecspect_shared_18,"pe_go"=ecspect_shared_19,"elf_go"=ecspect_shared_19,"macho_go"=ecspect_shared_19,"other"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["non_native"]}},"forbidden"=["imported_symbol_refs"]},"unresolved"={"fields"={"other_imports"={"required"=true,"cardinality"="array","min_length"=0},"other_import_kind"={"required"=true,"cardinality"="scalar","allowed_values"=["unresolved"]}},"forbidden"=["imported_symbol_refs"]},"mixed"={"fields"={"imported_symbol_refs"={"required"=true,"cardinality"="array"}}}},"untagged"={"forbidden"=["imported_symbol_refs","other_imports","other_import_kind"]}},"value_variants"=[{"field"="embedded_name_kind","required"=false,"cases"={"windows_internal_name"=ecspect_shared_21,"non_pe"=ecspect_shared_21,"unresolved"=ecspect_shared_21},"untagged"={"forbidden"=["embedded_name"]}},{"field"="version_kind","required"=false,"cases"={"non_pe"=ecspect_shared_25,"unresolved"=ecspect_shared_25},"untagged"={"forbidden"=["reported_version"]}}],"dependent_any_of"={"other_imports"=[["other_import_kind"]],"other_import_kind"=[["other_imports"]]}},"pe.go_imports"=ecspect_shared_20,"elf.go_imports"=ecspect_shared_20,"macho.go_imports"=ecspect_shared_20},"variant"={"field"="ecspect.context.role","required"=false,"untagged"={"fields"={},"forbidden"=["ecspect.classification","ecspect.fingerprint","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"]},"cases"={"malware_path"={"fields"={"path"={"cardinality"="scalar","required"=true}},"forbidden"=["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","ecspect.fingerprint","x509","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"]},"infected_file"={"fields"=ecspect_shared_13,"variant"={"field"="type","required"=false,"cases"={"file"=ecspect_shared_24,"dir"=ecspect_shared_14,"symlink"=ecspect_shared_14,"char_device"=ecspect_shared_14,"block_device"=ecspect_shared_14,"socket"=ecspect_shared_14,"fifo"=ecspect_shared_14},"untagged"=ecspect_shared_16},"dependent_any_of"=ecspect_shared_15,"not_together"=[["ecspect.download.kind","ecspect.download.unmapped_code"]],"forbidden"=["ecspect.fingerprint"]},"file_fingerprint"={"fields"={"ecspect.fingerprint"={"cardinality"="scalar"},"ecspect.fingerprint.algorithm"={"cardinality"="scalar"},"ecspect.fingerprint.algorithm_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,19,20,99]},"ecspect.fingerprint.unmapped_value"={"cardinality"="scalar"},"ecspect.fingerprint.encoding"={"cardinality"="scalar"},"ecspect.fingerprint.encoding_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.fingerprint.serialization"={"cardinality"="scalar"},"ecspect.fingerprint.serialization_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"hash.sha512"={"cardinality"="scalar"},"hash.ssdeep"={"cardinality"="scalar"},"hash.tlsh"={"cardinality"="scalar"},"hash.quickxorhash"={"cardinality"="scalar"},"hash.sha224"={"cardinality"="scalar"},"hash.sha384"={"cardinality"="scalar"},"hash.sha512_224"={"cardinality"="scalar"},"hash.sha512_256"={"cardinality"="scalar"},"hash.sha3_224"={"cardinality"="scalar"},"hash.sha3_256"={"cardinality"="scalar"},"hash.sha3_384"={"cardinality"="scalar"},"hash.sha3_512"={"cardinality"="scalar"},"hash.xxh3_64"={"cardinality"="scalar"},"hash.xxh3_128"={"cardinality"="scalar"},"pe.imphash"={"cardinality"="scalar"}},"not_together"=ecspect_shared_17,"forbidden"=["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","hash.cdhash","x509","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"],"one_of"=[["hash.md5"],["hash.sha1"],["hash.sha256"],["hash.sha512"],["hash.ssdeep"],["hash.tlsh"],["hash.quickxorhash"],["hash.sha224"],["hash.sha384"],["hash.sha512_224"],["hash.sha512_256"],["hash.sha3_224"],["hash.sha3_256"],["hash.sha3_384"],["hash.sha3_512"],["hash.xxh3_64"],["hash.xxh3_128"],["pe.imphash"],["ecspect.fingerprint.unmapped_value"]],"any_of"=ecspect_shared_40,"dependent_values"=[ecspect_shared_43,ecspect_shared_41,ecspect_shared_36,ecspect_shared_38,ecspect_shared_39,ecspect_shared_42,ecspect_shared_26,ecspect_shared_35,ecspect_shared_37,ecspect_shared_27,ecspect_shared_28,ecspect_shared_29,ecspect_shared_30,ecspect_shared_31,ecspect_shared_32,ecspect_shared_34,ecspect_shared_33,{"field"="ecspect.fingerprint.algorithm","equals"="imphash","any_of"=[["pe.imphash"]]}],"dependent_any_of"=ecspect_shared_22},"certificate_fingerprint"={"fields"={"ecspect.fingerprint"={"cardinality"="scalar"},"ecspect.fingerprint.algorithm"={"cardinality"="scalar","allowed_values"=["md5","sha1","sha256","sha512","ssdeep","tlsh","quickxorhash","sha224","sha384","sha512_224","sha512_256","sha3_224","sha3_256","sha3_384","sha3_512","xxh3_64","xxh3_128"]},"ecspect.fingerprint.algorithm_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_algorithm_code"={"cardinality"="scalar","allowed_values"=[0,18,19,20,99]},"ecspect.fingerprint.unmapped_value"={"cardinality"="scalar"},"ecspect.fingerprint.encoding"={"cardinality"="scalar"},"ecspect.fingerprint.encoding_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_encoding_code"={"cardinality"="scalar","allowed_values"=[0,99]},"ecspect.fingerprint.serialization"={"cardinality"="scalar"},"ecspect.fingerprint.serialization_label"={"cardinality"="scalar"},"ecspect.fingerprint.unmapped_serialization_code"={"cardinality"="scalar","allowed_values"=[0,99]},"hash.md5"={"cardinality"="scalar"},"hash.sha1"={"cardinality"="scalar"},"hash.sha256"={"cardinality"="scalar"},"hash.sha512"={"cardinality"="scalar"},"hash.ssdeep"={"cardinality"="scalar"},"hash.tlsh"={"cardinality"="scalar"},"hash.quickxorhash"={"cardinality"="scalar"},"hash.sha224"={"cardinality"="scalar"},"hash.sha384"={"cardinality"="scalar"},"hash.sha512_224"={"cardinality"="scalar"},"hash.sha512_256"={"cardinality"="scalar"},"hash.sha3_224"={"cardinality"="scalar"},"hash.sha3_256"={"cardinality"="scalar"},"hash.sha3_384"={"cardinality"="scalar"},"hash.sha3_512"={"cardinality"="scalar"},"hash.xxh3_64"={"cardinality"="scalar"},"hash.xxh3_128"={"cardinality"="scalar"}},"not_together"=ecspect_shared_17,"forbidden"=["ecspect.classification","ecspect.attribute_observation","ecspect.details","ecspect.confidentiality","ecspect.drive","ecspect.encryption","ecspect.tags","ecspect.kind","ecspect.download","code_signature","hash.cdhash","x509","pe.imphash","pe.imports","elf.imports","macho.imports","pe.original_file_name","pe.file_version","ecspect.binary_observation","pe.go_imports","elf.go_imports","macho.go_imports","ecspect.classification_sources"],"one_of"=[["hash.md5"],["hash.sha1"],["hash.sha256"],["hash.sha512"],["hash.ssdeep"],["hash.tlsh"],["hash.quickxorhash"],["hash.sha224"],["hash.sha384"],["hash.sha512_224"],["hash.sha512_256"],["hash.sha3_224"],["hash.sha3_256"],["hash.sha3_384"],["hash.sha3_512"],["hash.xxh3_64"],["hash.xxh3_128"],["ecspect.fingerprint.unmapped_value"]],"any_of"=ecspect_shared_40,"dependent_values"=[ecspect_shared_43,ecspect_shared_41,ecspect_shared_36,ecspect_shared_38,ecspect_shared_39,ecspect_shared_42,ecspect_shared_26,ecspect_shared_35,ecspect_shared_37,ecspect_shared_27,ecspect_shared_28,ecspect_shared_29,ecspect_shared_30,ecspect_shared_31,ecspect_shared_32,ecspect_shared_34,ecspect_shared_33],"dependent_any_of"=ecspect_shared_22},"source_file"={"fields"=ecspect_shared_13,"variant"={"field"="type","required"=false,"cases"={"file"=ecspect_shared_24,"dir"=ecspect_shared_14,"symlink"=ecspect_shared_14,"char_device"=ecspect_shared_14,"block_device"=ecspect_shared_14,"socket"=ecspect_shared_14,"fifo"=ecspect_shared_14},"untagged"=ecspect_shared_16},"dependent_any_of"=ecspect_shared_15,"not_together"=[["ecspect.download.kind","ecspect.download.unmapped_code"]],"forbidden"=["ecspect.fingerprint","ecspect.classification","ecspect.classification_sources"]},"related_file"={"fields"=ecspect_shared_13,"variant"={"field"="type","required"=false,"cases"={"file"=ecspect_shared_24,"dir"=ecspect_shared_14,"symlink"=ecspect_shared_14,"char_device"=ecspect_shared_14,"block_device"=ecspect_shared_14,"socket"=ecspect_shared_14,"fifo"=ecspect_shared_14},"untagged"=ecspect_shared_16},"dependent_any_of"=ecspect_shared_15,"not_together"=[["ecspect.download.kind","ecspect.download.unmapped_code"]],"forbidden"=["ecspect.fingerprint"]}}},"presence"={"untagged"=true,"max_occurrences"=1,"cases"=["source_file"]}} in
let ecspect_shared_1 = {"cardinality"="scalar"} in
let ecspect_shared_2 = {"cardinality"="scalar","required"=true} in
let ecspect_shared_3 = {"producer"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string"]}}},"common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["uuid"]}}},"producer_common"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid"]}}},"producer_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","long_decimal"]}}},"producer_common_numeric"={"fields"={"entity_id"={"required"=true,"cardinality"="array","keyword_tuple"=["string","uuid","long_decimal"]}}}} in
let ecspect_shared_4 = {"cardinality"="scalar_or_array","fields"={"ecspect.context.role"={"cardinality"="scalar","allowed_values"=["sensor","classification_policy","file_entity","signature_developer","certificate_identity","credential","scheduled_job","session","ai_model","ai_agent","network_interface","peripheral","resource","databucket","database","data_table","iam_role","query_info","scim_resource","sso_resource","security_control_scan","script","observable_advisory","observable_endpoint","token"]}}} in
let ecspect_shared_5 = {"required"=true,"cardinality"="scalar"} in
let ecspect_shared_6 = {"fields"={"ecspect.group"={"cardinality"="scalar","fields"={"privilege_layout"={"cardinality"="scalar","allowed_values"=["empty","native_user","native_target_user","native_effective_user","native_service","native_origin_service","native_target_service"]}},"forbidden"=["primary_subject_ref","type_ref"]}}} in
let ecspect_shared_7 = {"fields"={"thread.id"={"required"=true,"cardinality"="array","min_items"=2,"max_items"=2}}} in
let ecspect_shared_8 = {"fields"={"native_scope"={"allowed_values"=["target"]}},"cardinality"="array"} in
let ecspect_shared_9 = {"cardinality"="array","lexical"="environment_binding"} in
let ecspect_shared_10 = {"cardinality"="array","minimum"=0} in
let ecspect_shared_11 = [["ecspect.environment.reported_bindings","ecspect.environment.capture"]] in
let ecspect_shared_12 = [["ecspect.environment.reported_bindings"]] in
# Complete source subject bodies, with original component ownership.
{
  "kernel" = (
# evidence selection / kernel: complete local source facts and their owned rules.
{
  "cases" = {
    "kernel" = {
      "fields" = {
        "entity.target" = ecspect_shared_4,
        "group" = ecspect_shared_6,
        "entity.name" = ecspect_shared_2,
        "entity.sub_type" = {
          "cardinality" = "scalar",
          "allowed_values" = ["shared_mutex", "system_call"],
        },
        "ecspect.target.kernel" = {
          "fields" = {
            "system_call_ref" = {
              "cardinality" = "scalar",
            },
            "path" = {
              "cardinality" = "scalar",
            },
            "is_system" = {
              "cardinality" = "scalar",
            },
          },
        },
        "file" = ecspect_shared_0,
        "ecspect.target.peripheral_observation" = ecspect_shared_8,
        "ecspect.target.kernel.unmapped_type_code" = {
          "cardinality" = "scalar",
          "allowed_values" = [0, 99],
        },
        "ecspect.target.kernel.type_label" = {
          "cardinality" = "scalar",
        },
      },
      "forbidden" = [
        "ecspect.target.service.source_layout",
        "ecspect.target.query.service_ref",
        "ecspect.target.file",
        "ecspect.target.group",
        "ecspect.target.job",
        "ecspect.target.module",
        "ecspect.target.network",
        "ecspect.target.session",
        "ecspect.target.startup",
        "ecspect.target.registry",
        "ecspect.target.user_group_permission_link",
        "ecspect.target.target_user_group_permission_link",
        "ecspect.target.module_invocation",
        "ecspect.target.module_parameter",
      ],
      "not_together" = [
        ["entity.sub_type", "ecspect.target.kernel.unmapped_type_code"],
      ],
      "dependent_values" = [
        {
          "field" = "ecspect.target.kernel.unmapped_type_code",
          "equals" = 99,
          "any_of" = [
            ["ecspect.target.kernel.type_label"],
          ],
        },
      ],
      "any_of" = [
        ["entity.sub_type"],
        ["ecspect.target.kernel.unmapped_type_code"],
      ],
    },
  },
  "record_references" = {
    "kernel_invoked_system_call" = {
      "source" = {
        "root" = "ecspect.target.kernel",
        "descend" = [
          {
            "field" = "system_call_ref",
          },
        ],
      },
      "target" = {
        "root" = "event.action",
        "value_type" = "string",
      },
    },
  },
}

  ),
  "module" = (
# evidence selection / module: complete local source facts and their owned rules.
{
  "cases" = {
    "module" = {
      "fields" = {
        "entity.target" = ecspect_shared_4,
        "group" = ecspect_shared_6,
        "dll" = {
          "cardinality" = "scalar_or_array",
          "fields" = {
            "ecspect.context.role" = {
              "cardinality" = "scalar",
            },
          },
          "variant" = {
            "field" = "ecspect.context.role",
            "required" = false,
            "untagged" = {
              "fields" = {
                "name" = ecspect_shared_2,
                "path" = {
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
              },
            },
            "cases" = {
              "loaded_module" = {
                "fields" = {
                  "name" = ecspect_shared_2,
                },
              },
            },
          },
          "presence" = {
            "untagged" = true,
            "max_occurrences" = 1,
          },
        },
        "entity.sub_type" = {
          "cardinality" = "scalar",
        },
        "ecspect.target.module" = {
          "required" = true,
        },
        "file" = ecspect_shared_0,
        "ecspect.target.peripheral_observation" = ecspect_shared_8,
      },
      "forbidden" = [
        "ecspect.target.service.source_layout",
        "ecspect.target.query.service_ref",
        "ecspect.target.kernel",
        "ecspect.target.file",
        "ecspect.target.group",
        "ecspect.target.job",
        "ecspect.target.network",
        "ecspect.target.session",
        "ecspect.target.startup",
        "ecspect.target.registry",
        "ecspect.target.user_group_permission_link",
        "ecspect.target.target_user_group_permission_link",
      ],
    },
  },
}

  ),
  process = (
# evidence selection / process: complete local source facts and their owned rules.
{
  "cases" = {
    "process" = {
      "fields" = {
        "entity.target" = ecspect_shared_4,
        "group" = ecspect_shared_6,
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
                "ecspect.environment.reported_bindings" = ecspect_shared_9,
                "ecspect.environment.capture" = {
                  "cardinality" = "scalar",
                },
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_10,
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
                "ecspect.environment.capture" = ecspect_shared_12,
                "ecspect.environment.reported_name_equals_count" = ecspect_shared_11,
              },
              "value_variants" = [
                {
                  "field" = "ecspect.identity.thread_layout",
                  "required" = false,
                  "untagged" = {
                    "fields" = {
                      "thread.id" = ecspect_shared_1,
                    },
                  },
                  "cases" = {
                    "legacy" = {
                      "fields" = {
                        "thread.id" = ecspect_shared_5,
                      },
                    },
                    "current" = {
                      "fields" = {
                        "thread.id" = ecspect_shared_5,
                      },
                    },
                    "legacy_current" = ecspect_shared_7,
                  },
                },
              ],
              "variant" = {
                "field" = "ecspect.identity.layout",
                "required" = false,
                "untagged" = {
                  "fields" = {
                    "entity_id" = ecspect_shared_1,
                  },
                },
                "cases" = ecspect_shared_3,
              },
            },
            "env_vars" = ecspect_shared_9,
            "ecspect.environment.native_name_equals_count" = ecspect_shared_10,
            "ecspect.environment.reported_bindings" = ecspect_shared_9,
            "ecspect.environment.capture" = {
              "cardinality" = "scalar",
            },
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_10,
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
          "required" = true,
          "dependent_any_of" = {
            "ecspect.environment.native_name_equals_count" = [
              ["env_vars"],
            ],
            "ecspect.environment.reported_bindings" = [
              ["ecspect.environment.capture"],
            ],
            "ecspect.environment.capture" = ecspect_shared_12,
            "ecspect.environment.reported_name_equals_count" = ecspect_shared_11,
          },
          "value_variants" = [
            {
              "field" = "ecspect.identity.thread_layout",
              "required" = false,
              "untagged" = {
                "fields" = {
                  "thread.id" = ecspect_shared_1,
                },
              },
              "cases" = {
                "legacy" = {
                  "fields" = {
                    "thread.id" = ecspect_shared_5,
                  },
                },
                "current" = {
                  "fields" = {
                    "thread.id" = ecspect_shared_5,
                  },
                },
                "legacy_current" = ecspect_shared_7,
              },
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
            "cases" = ecspect_shared_3,
          },
        },
        "file" = ecspect_shared_0,
        "ecspect.target.peripheral_observation" = ecspect_shared_8,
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
        "ecspect.target.registry",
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

let pool = "ecspect.target.endpoint_observation" in
let text_leaves = ["instance_uid", "interface_name", "interface_uid", "mac_vendor", "subnet_uid",
                   "type", "uid", "vlan_uid", "vpc_uid", "zone"] in
let scalar = {cardinality = "scalar"} in
let peer_container = import "network-file-peer-container-shape.ncl" in
let peer_hardware = import "network-file-peer-hardware-shape.ncl" in
let peer_owner = import "network-file-peer-owner-shape.ncl" in
let peer_directory = import "network-file-peer-directory-shape.ncl" in
let manager_metadata = import "network-file-peer-manager-metadata.ncl" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let pool_text = ["desc", "domain", "name", "type", "uid", "uid_alt"] in
let pool_fields = std.record.from_array
  (std.array.map (fun leaf => {field = leaf, value = scalar}) pool_text) in
let reported_pool = scalar & {
  fields = pool_fields & {privileges = {cardinality = "array"}, uid_numeric = scalar},
  dependent_any_of = {uid_numeric = [["uid"]]},
} in
let os_text = ["build", "country", "cpe_name", "edition", "kernel_release",
               "lang", "sp_name", "type", "version"] in
let os_fields = std.record.from_array
  (std.array.map (fun leaf => {field = leaf, value = scalar}) os_text) in
let os_decimal = scalar & {lexical = "integer_decimal"} in
let reported_os = scalar & {
  fields = os_fields & {
    name = scalar & {required = true},
    type_id = scalar & {
      required = true, allowed_values = [0, 99, 100, 101, 200, 201, 300, 301, 302, 400, 401, 402],
    },
    cpu_bits = scalar,
    cpu_bits_decimal = os_decimal,
    sp_ver = scalar,
    sp_ver_decimal = os_decimal,
  },
  not_together = [["cpu_bits", "cpu_bits_decimal"], ["sp_ver", "sp_ver_decimal"]],
} in
let location_text = ["city","continent","country","desc","geohash","isp","postal_code","provider","region"] in
let location_fields = std.record.from_array
  (std.array.map (fun leaf => {field = leaf, value = scalar}) location_text) in
let location_axis = scalar & {lexical = "json_number"} in
let reported_location = scalar & {
  fields = location_fields & {
    is_on_premises = scalar,
    point = scalar,
    latitude_decimal = location_axis,
    longitude_decimal = location_axis,
  },
  any_of = [["city"],["country"],["postal_code"],["region"]],
  not_together = [["point","latitude_decimal"],["point","longitude_decimal"],["latitude_decimal","longitude_decimal"]],
} in
let directory = scalar & {fields = peer_directory.fields & {location = reported_location}} in
let manager_chain = {
  cardinality = "array",
  min_items = 1,
  fields = {owner = peer_owner.body & {required = true}, owner_directory = directory},
  dependent_any_of = {owner_directory = [["owner"]]},
} in
let typed = scalar & {
  fields = std.record.from_array (std.array.map (fun leaf => {field = leaf, value = scalar}) text_leaves) & {
    mac = scalar & {lexical = "ocsf_mac", min_length = 17, max_length = 17},
    pool = reported_pool,
    os = reported_os,
    location = reported_location,
    container = peer_container.body,
    hw_info = peer_hardware.body,
    owner = peer_owner.body,
    owner_directory = directory,
    owner_manager_chain = manager_chain,
    uid_numeric = scalar,
    type_id = scalar & {allowed_values = std.array.generate (fun i => i) 16 @ [99]},
    namespace_pid = scalar,
    namespace_pid_decimal = scalar & {lexical = "integer_decimal"},
  },
  not_together = [["namespace_pid", "namespace_pid_decimal"]],
  dependent_any_of = {owner_directory = [["owner"]], owner_manager_chain = [["owner_directory", "owner"]]},
} in
let metadata = fun kind leaves => std.array.map (fun leaf => {
  path = "%{pool}.reported_details.%{leaf}", type = kind,
}) leaves in
{
  extend_native = fun previous =>
    let owner = previous.fields."%{pool}" in
    let updated = set "fields" (owner.fields & {reported_details = typed}) owner in
    set "fields" (set pool updated previous.fields) previous,
  extend_projection = fun previous =>
    set "peer_records" (previous.peer_records & {reported_details = true}) previous,
  extend_object = fun previous => set "fields" (previous.fields
    @ metadata "keyword" (text_leaves @ ["namespace_pid_decimal", "mac", "pool.privileges"]
      @ std.array.map (fun field => "pool.%{field}") pool_text)
    @ metadata "long" ["uid_numeric", "type_id", "namespace_pid", "pool.uid_numeric"]
    @ metadata "keyword" (["os.cpu_bits_decimal", "os.sp_ver_decimal", "os.name"]
      @ std.array.map (fun leaf => "os.%{leaf}") os_text)
    @ metadata "long" ["os.cpu_bits", "os.sp_ver", "os.type_id"]
    @ metadata "keyword" (["location.latitude_decimal","location.longitude_decimal"]
      @ std.array.map (fun leaf => "location.%{leaf}") location_text)
    @ metadata "geo_point" ["location.point"]
    @ metadata "boolean" ["location.is_on_premises"]
    @ metadata "object" ["pool", "os", "location"]
    @ peer_container.metadata
    @ peer_hardware.metadata
    @ peer_owner.metadata
    @ peer_directory.metadata
    @ manager_metadata
  ) previous,
}

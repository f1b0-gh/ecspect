# Derive the proxy reference graph from the current connection and session shape.
let base = import "../../catalogue/library/catalogue/source-connections.ncl" in
let composition = import "../../catalogue/library/composition.ncl" in
let principal = "ecspect.target.connection_observation" in
let observation_path = "event.ecspect.proxy_connection_observation" in
let carrier_path = "ecspect.target.proxy_connection_network" in
let rebind_source = fun source =>
  (std.record.remove "root" source) & {root = observation_path} in
let rebind_endpoint = fun target =>
  if target.root == "network" then
    (std.record.remove "root" target) & {root = carrier_path}
  else if target.root == "entity.target" && std.record.has_field "variant" target
    && std.array.elem target.variant ["connection", "session"] then
    (std.record.remove "variant" target) & {variant = "proxy_%{target.variant}"}
  else target in
let rebind_target = fun target =>
  let rebound = rebind_endpoint target in
  if std.record.has_field "alternatives" target then
    (std.record.remove "alternatives" rebound) & {
      alternatives = std.array.map rebind_endpoint target.alternatives,
    }
  else rebound in
let rebind = fun name =>
  let reference = std.record.get name base.record_references in
  {
    "%{std.string.replace "finding_connection_" "proxy_connection_" name}" =
      (std.record.remove "source" (std.record.remove "target" reference)) & {
        source = rebind_source reference.source,
        target = rebind_target reference.target,
      },
  } in
{
  observation = observation_path,
  carrier = carrier_path,
  fields = {"%{observation_path}" = std.record.get principal base.fields},
  record_references = composition.fields
    (std.array.fold_left (fun references name => references & {"%{name}" = rebind name})
      {} (std.record.fields base.record_references)),
}

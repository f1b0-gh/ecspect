# Reuse the network carrier, observation, session and identity declarations.
let carrier = import "network-connection-carrier.ncl" in
let observation = import "network-connection-selection.ncl" in
let root = "ecspect.target.connection_observation" in
let remove = fun key value => if std.record.has_field key value then std.record.remove key value else value in
fun mode body =>
let selected = if mode == "event" then body
  else if mode == "state" then
    let direction = body.fields."network.direction" in
    let optional_direction = (remove "network.direction" body.fields) & {
      "network.direction" = remove "required" direction,
    } in
    (remove "any_of" (remove "fields" body)) & {
      fields = optional_direction,
      any_of = [["network.direction"], [root]],
    }
  else false | std.contract.from_predicate (fun _ => false) in
let extended = observation (carrier selected) in
let scalar_network = (remove "cardinality" extended.fields.network) & {cardinality = "scalar"} in
(remove "fields" extended) & {
  fields = (remove "network" extended.fields) & {
    network = scalar_network,
    "%{root}" = {min_items = 1},
  },
}

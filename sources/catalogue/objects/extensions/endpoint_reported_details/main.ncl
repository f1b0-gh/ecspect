let source = import "../endpoint_observation/before-reported-details.ncl" in
let reuse = import "../../../library/ecs-reuse.ncl" in
{"name"="endpoint_reported_details","instantiated_as"="reported_details","roles"=["target"],"state_graph"=false} & {
 fields = std.array.filter (fun field => std.string.is_match "^ecspect[.]target[.]endpoint_observation[.]reported_details[.]" field.path) source.fields
   |> std.array.map (fun field => if field.path == "ecspect.target.endpoint_observation.reported_details.mac" then reuse field.path "source.mac" else field),
}

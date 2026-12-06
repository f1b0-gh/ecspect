let asn = import "reported-proxy-autonomous-system.ncl" in
let os_model = import "reported-proxy-os.ncl" in
let location_model = import "reported-proxy-location.ncl" in
let hardware_model = import "reported-proxy-hardware.ncl" in
let agents_model = import "reported-proxy-agents.ncl" in
let extension_objects = fun definitions => std.array.fold_left (fun objects name =>
  objects & {"objects/extensions/%{name}" = std.record.get name definitions}
) {} (std.record.fields definitions) in
{
  projection = {
    os = os_model.projection,
    location = location_model.projection,
    hardware = hardware_model.projection,
    agents = agents_model.projection,
  },
  placements = asn.placements & os_model.placements & location_model.placements,
  nested_policy = {proxy_hardware = hardware_model.nested_policy, proxy_agents = agents_model.nested_policy},
  schema = fun original => agents_model.schema (hardware_model.schema (location_model.schema (os_model.schema (asn.schema original)))),
  relay_authority = fun original => agents_model.relay_authority (hardware_model.relay_authority original),
  objects = extension_objects (hardware_model.authority & agents_model.authority
    & {
      proxy_autonomous_system = asn.authority,
      proxy_os_observation = os_model.authority,
      proxy_location_report = location_model.authority,
    }),
}

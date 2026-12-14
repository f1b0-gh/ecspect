let ownership = import "reported-smb-dce-rpc-owner.ncl" in
let reserved = fun route =>
  if route.target.kind == "record" then
    (std.record.remove "target" route) & {
      target = (std.record.remove "definition" route.target) & {
        definition = "records/smb_dce_rpc_unclassified",
      },
    }
  else route
in
{
  format_version = 1,
  id = "ocsf.smb_activity.reported_dce_rpc",
  source = ownership.source,
  routes = std.array.map reserved ownership.routes,
  rules = [],
  fresh_records = {
    id = "reported_smb_dce_rpc",
    meaning = "Preserve the reported DCE/RPC record and its own required interface on the SMB event.",
    records.reported_smb_dce_rpc = std.record.remove "source" (std.record.remove "routes" ownership),
  },
}

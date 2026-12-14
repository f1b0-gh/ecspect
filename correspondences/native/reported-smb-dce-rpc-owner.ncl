# Keep the interface on the reported DCE/RPC occurrence within the SMB event.
let ownership = import "smb_activity_primary_file.ncl" in
{
  source = ownership.source,
  routes = ownership.routes,
  source_path = ["dce_rpc"],
  target_path = "event.ecspect.dce_rpc",
  interface = {
    source = "rpc_interface",
    target = "interface",
    fields = {
      uuid = {target = "uuid", required = true, lexical = "uuid"},
      version = {target = "version", required = true},
      ack_reason = {signed_long = "ack_reason", exact_decimal = "ack_reason_decimal"},
      ack_result = {signed_long = "ack_result", exact_decimal = "ack_result_decimal"},
    },
  },
  fields = {
    command = {target = "command"},
    command_response = {target = "command_response"},
    flags = {target = "flags", required = true, representation = 'OrderedTextArray},
    opnum = {signed_long = "opnum", exact_decimal = "opnum_decimal"},
  },
}

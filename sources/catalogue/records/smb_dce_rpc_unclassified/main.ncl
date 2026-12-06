# Give reserved SMB routes the same optional DCE/RPC record as classified SMB.
let prior = import "../unclassified/main.ncl" in
let protocols = import "../../events/endpoint/file/network/protocols.ncl" in
let path = "event.ecspect.dce_rpc" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = prior.schema.fields & {"%{path}" = protocols.fields."%{path}"},
  },
}

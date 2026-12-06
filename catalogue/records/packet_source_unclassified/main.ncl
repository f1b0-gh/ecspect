# Retain packet facts without inventing a classified activity.
let prior = import "../unclassified/main.ncl" in
let packet = import "../../profiles/network/packet_source_context/main.ncl" in
let composition = import "../../library/composition.ncl" in
(std.record.remove "schema" prior) & {
  schema = (std.record.remove "fields" prior.schema) & {
    fields = composition.fields {
      base = prior.schema.fields,
      packets = packet.schema.fields,
    },
  },
}

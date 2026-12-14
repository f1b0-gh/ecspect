let ordinary_component = import "network-traffic-schema.ncl" in
let cumulative_component = import "network-cumulative-traffic-schema.ncl" in
let composition = import "composition.ncl" in
fun required_domain native_classes => {
  name="network_cumulative_traffic",classes=native_classes,
  requirements={domain=required_domain,format_version=1},
  schema={format_version=1,
    fields=composition.fields {ordinary=ordinary_component.fields,cumulative=cumulative_component.fields,
      common={"event.action"={cardinality="scalar"},"network.protocol"={cardinality="scalar"}}},
    record_references=composition.fields {ordinary=ordinary_component.record_references,cumulative=cumulative_component.record_references},
  },
}

let proxy=import "network-proxy-traffic-schema.ncl" in
fun required_domain native_classes => {
 name="network_proxy_traffic",classes=native_classes,
 requirements={domain=required_domain,format_version=1},
 schema={format_version=1,fields=proxy.fields & {"event.action"={cardinality="scalar"}},record_references=proxy.record_references},
}

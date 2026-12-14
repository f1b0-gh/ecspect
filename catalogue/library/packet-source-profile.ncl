let packet = import "../profiles/network/packet_source_context/main.ncl" in
fun required_domain native_classes =>
(std.record.remove "requirements" packet) & {
  classes = native_classes,
  requirements = {format_version = 1, domain = required_domain},
}

# Keep the operation's scope and each ordered port occurrence.
let projection = fun prefix => {
  port = {target = "%{prefix}port", minimum = 0, maximum = 65535, required = true},
  protocol_name = {target = "%{prefix}protocol_name"},
  protocol_num = {signed_long = "%{prefix}protocol_num", exact_decimal = "%{prefix}protocol_num_decimal"},
} in
{
  source = "open_ports",
  source_object = "port_info",
  observed = projection "",
  requested = projection "desired_",
}

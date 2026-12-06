# Network Activity classification and independently supplied route evidence.
let activities = [
  { uid = 1, action = "connection_open" },
  { uid = 2, action = "connection_close" },
  { uid = 3, action = "connection_reset" },
  { uid = 4, action = "connection_fail" },
  { uid = 5, action = "connection_refuse" },
  { uid = 6, action = "traffic" },
  { uid = 7, action = "listen" },
] in
std.array.map (fun entry => {
  source_activities = [entry.uid],
  target = {
    kind = "event", definition = "events/network/network",
    activity = entry.action, profiles = [],
  },
  context = [{ predicate = "nonempty_text", path = "network.protocol" }],
}) activities @ [{
  source_activities = [0, 99],
  target = { kind = "record", definition = "records/unclassified" },
}]

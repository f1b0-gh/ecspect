let original_root = "event.ecspect.traffic_observation" in
let new_root = "event.ecspect.cumulative_traffic_observation" in
{
  current_root = original_root,
  cumulative_root = new_root,
  rebase_path = std.string.replace original_root new_root,
  owner_reference = "ecspect.target.event.cumulative_traffic_ref",
  without = fun names value => std.array.fold_left
    (fun acc name => if std.record.has_field name acc then std.record.remove name acc else acc)
    value names,
  counters = [
    {source="bytes",native="network.bytes"},
    {source="bytes_in",native="destination.bytes"},
    {source="bytes_out",native="source.bytes"},
    {source="packets",native="network.packets"},
    {source="packets_in",native="destination.packets"},
    {source="packets_out",native="source.packets"},
  ],
}

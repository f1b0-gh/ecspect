# The deprecated hardware pair and its per-processor successor share the same
# source vocabulary. Each uses a separate native owner, label and reserved code.
fun normalized reported reserved =>
{
  source = "cpu_architecture_id",
  source_label = "cpu_architecture",
  target = normalized,
  target_label = reported,
  target_unmapped = reserved,
  require_other_label = true,
  known_values = [
    {source_id = 1, target_value = "x86"},
    {source_id = 2, target_value = "arm"},
    {source_id = 3, target_value = "risc_v"},
  ],
}

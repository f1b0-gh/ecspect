# Keep the epoch milliseconds and the optional producer spelling on their own leaves.
let pair = fun source destination => {
  source_field = source,
  source_datetime_field = "%{source}_dt",
  target_millis = destination,
  target_datetime = "%{destination}_text",
} in
fun declaration =>
  if declaration.fresh_records.id == "reported_job_triggers"
  then declaration & {fresh_records.records.timestamps = [
    pair "last_run_time" "last_run_at",
    pair "next_run_time" "next_run_at",
  ]}
  else declaration

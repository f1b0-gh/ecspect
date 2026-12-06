let activity_donor = import "scheduled_job_activity_job_file.ncl" in
let query_donor = import "job_query_job_file.ncl" in
let group = fun donor => {
  format_version = 1,
  id = "ocsf.%{donor.source.class}.reported_job",
  source = donor.source,
  routes = std.array.map (fun route =>
    if route.target.kind == "record" then route & {
      target.definition | force = "records/reported_job_source_context",
    } else route
  ) donor.routes,
  rules = [],
  fresh_records = {
    id = "reported_job",
    meaning = "Construct the reported Job subject from its name or mechanism. Preserve the supplied UID and type label without resolving them to an observed entity or modifying independently reported job configuration.",
    records = {
      source_path = ["job"],
      source_object = "job",
      target_collection = "ecspect.target.job.reported",
      target_shape = "scalar",
      require_source = true,
      fields = [
        {source = "name", target = "name"},
        {source = "uid", target = "uid"},
      ],
      enumerations = [{
        source = "type_id",
        source_label = "type",
        target = "mechanism",
        target_label = "mechanism_label",
        target_unmapped = "unmapped_mechanism_code",
        require_other_label = false,
        label_policy = "preserve_reported",
        known_values = [
          {source_id = 1, target_value = "task_scheduler"},
          {source_id = 2, target_value = "cron"},
          {source_id = 3, target_value = "systemd"},
          {source_id = 4, target_value = "launchd"},
        ],
      }],
      linked_records = [],
    },
  },
} in
{activity = group activity_donor, query = group query_donor}

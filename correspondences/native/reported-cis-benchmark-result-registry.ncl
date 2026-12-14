let declared = import "reported-cis-benchmark-result-owner.ncl" in
let csv_authority = import "reported-cis-benchmark-result-csv.ncl" in
fun selection =>
  {
    format_version = 1,
    id = "ocsf.config_state.reported_cis_benchmark_result.configuration_%{selection}",
    source = declared.source,
    routes = declared.selections."%{selection}",
    rules = [],
    fresh_records = {
      id = "reported_cis_benchmark_result",
      meaning = "Preserve the reported Config State benchmark evaluation, ruleset, and remediation.",
      records.reported_cis_benchmark_result = {
        source_path = declared.source_path,
        owner = declared.owner,
        crosswalk = csv_authority,
      },
    },
  }

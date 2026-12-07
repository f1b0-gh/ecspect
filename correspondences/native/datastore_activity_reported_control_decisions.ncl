let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.datastore_activity.reported_control_decisions" (import "datastore_activity_whois.ncl")

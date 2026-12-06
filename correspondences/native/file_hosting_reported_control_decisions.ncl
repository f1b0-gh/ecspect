let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.file_hosting.reported_control_decisions" (import "file_hosting_whois.ncl")

let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.account_change.reported_control_decisions" (import "account_change_whois.ncl")

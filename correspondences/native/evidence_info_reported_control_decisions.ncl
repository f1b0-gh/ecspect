let build = import "../library/security-control-source-decisions.ncl" in
build "ocsf.evidence_info.reported_control_decisions" (import "evidence_info_whois_live_evidence.ncl")

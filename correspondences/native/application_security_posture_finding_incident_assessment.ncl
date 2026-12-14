let seed = import "application_security_posture_finding_status.ncl" in
(import "../library/finding-assessment.ncl") seed "ocsf.application_security_posture_finding.incident_assessment"

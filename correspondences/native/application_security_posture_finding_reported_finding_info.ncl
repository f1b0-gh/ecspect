let original = (import "required-finding-info.ncl") (import "application_security_posture_finding_creation_time.ncl") in
(import "finding-info-alternate-uid.ncl").projection original

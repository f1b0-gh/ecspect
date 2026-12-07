let original = (import "required-finding-info.ncl") (import "iam_analysis_finding_creation_time.ncl") in
(import "finding-info-alternate-uid.ncl").projection original

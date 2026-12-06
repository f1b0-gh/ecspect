let d = (import "before-proactive-scan-main.ncl") in (std.record.remove "schema" d) & {schema = ((import "../../../library/remediation-proactive-scan.ncl").schema) d.schema}

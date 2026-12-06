let result = import "../../../library/remediation-result-fields.ncl" in
({"classes"=["remediation"],"name"="remediation_result","requirements"={"domain"="response","format_version"=1}}) & {schema=({"format_version"=1}) & {fields=({}) & (import "../../../library/event-result-fields.ncl") & result.fields,not_together=[result.not_together.detail]}}

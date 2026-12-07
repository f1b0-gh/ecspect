# Explicit, finite source refinements of the complete supplied Finding body.
let source = import "../../library/catalogue/finding-source-selections.ncl" in
let evidence = import "../../library/catalogue/finding-evidence-presence.ncl" in
fun body =>
let common = body.fields in
let selector = "event.ecspect.source_schema.classification.schema_class" in
let compliance = common."event.ecspect.compliance" & {
  dependent_values = source.compliance_other_label,
} in
let vulnerabilities = (std.record.remove "cardinality" common.vulnerability) & {
  cardinality = "array", presence = source.vulnerabilities_presence,
} in
let modern_status = {
  "ecspect.target.finding.status" = common."ecspect.target.finding.status" & {allowed_values = ["new", "in_progress", "suppressed", "resolved", "archived", "deleted"]},
  "ecspect.target.finding.unmapped_status_code" = common."ecspect.target.finding.unmapped_status_code",
  "ecspect.target.finding.status_label" = common."ecspect.target.finding.status_label",
} in
let modern_labels = [{field = "ecspect.target.finding.unmapped_status_code", equals = 99, any_of = [["ecspect.target.finding.status_label"]]}] in
let modern = {
  detection_finding = {fields = modern_status, dependent_values = modern_labels},
  data_security_finding = {fields = modern_status, dependent_values = modern_labels},
  compliance_finding = {
    fields = modern_status & {"event.ecspect.compliance" = compliance & {required = true}},
    dependent_values = modern_labels,
  },
  vulnerability_finding = {
    fields = modern_status & {
      vulnerability = vulnerabilities & {required = true},
      "ecspect.target.finding.vulnerabilities_presence" = source.vulnerabilities_marker,
    }, dependent_values = modern_labels,
  },
  application_security_posture_finding = {
    fields = modern_status & {
      "event.ecspect.finding_context.application_ref" = common."event.ecspect.finding_context.application_ref",
      "event.ecspect.compliance" = compliance,
      "ecspect.target.remediation" = (std.record.remove "cardinality" common."ecspect.target.remediation") & {cardinality = "scalar"},
      vulnerability = vulnerabilities,
      "ecspect.target.finding.vulnerabilities_presence" = source.vulnerabilities_marker,
    }, any_of = source.asp_any_of, dependent_values = modern_labels,
  },
  iam_analysis_finding = {
    fields = modern_status & {
      "event.ecspect.access_analysis" = (std.record.remove "fields" common."event.ecspect.access_analysis") & {
        fields = (std.record.remove "accessors" common."event.ecspect.access_analysis".fields) & {
          accessors = common."event.ecspect.access_analysis".fields.accessors & {required = source.iam_accessors_required},
        },
      },
      "event.ecspect.finding_context.application_refs" = common."event.ecspect.finding_context.application_refs",
      "event.ecspect.finding_context.identity_metrics" = common."event.ecspect.finding_context.identity_metrics",
      "event.ecspect.permission_analysis" = common."event.ecspect.permission_analysis",
    }, any_of = source.iam_any_of, dependent_values = modern_labels,
  },
} in
let family = body.variant in
(std.record.remove "fields" (std.record.remove "variant" body)) & {
  fields = (std.record.remove "ecspect.target.finding_evidence" common) & {
    "ecspect.target.finding_evidence" = common."ecspect.target.finding_evidence" & {
      any_of = evidence.fields."ecspect.target.finding_evidence".any_of,
    },
    "ecspect.target.finding.vulnerabilities_presence" = source.vulnerabilities_marker,
  },
  variant = {
    field = family.field, required = true,
    cases = {
      primary = (std.record.remove "fields" family.cases.primary) & {
        fields = family.cases.primary.fields & {"%{selector}" = {cardinality = "scalar"}},
        variant = {field = selector, cases = modern},
      },
      legacy = (std.record.remove "fields" family.cases.legacy) & {
        fields = family.cases.legacy.fields & {"%{selector}" = {cardinality = "scalar"}},
        variant = {field = selector, cases = {security_finding = {
          fields = {
            "ecspect.target.finding.status" = common."ecspect.target.finding.status" & {allowed_values = source.legacy_statuses},
            "ecspect.target.finding.unmapped_state_code" = common."ecspect.target.finding.unmapped_state_code",
            "ecspect.target.finding.state_label" = common."ecspect.target.finding.state_label",
          }, one_of = source.legacy_one_of,
          dependent_values = [{field = "ecspect.target.finding.unmapped_state_code", equals = 99, any_of = [["ecspect.target.finding.state_label"]]}],
        }}},
      },
      incident = (std.record.remove "fields" family.cases.incident) & {
        fields = family.cases.incident.fields & {"%{selector}" = {cardinality = "scalar"}},
        variant = {field = selector, cases = {incident_finding = {
          fields = {
            "event.ecspect.finding_context.finding_info_refs" = common."event.ecspect.finding_context.finding_info_refs" & {required = source.finding_info_required},
            "event.ecspect.finding_context.assignee_group_ref" = common."event.ecspect.finding_context.assignee_group_ref",
            "event.ecspect.user_relationships.assignee_ref" = {cardinality = "scalar"},
            "ecspect.target.finding.status" = common."ecspect.target.finding.status" & {allowed_values = source.incident_statuses},
            "ecspect.target.finding.unmapped_status_code" = common."ecspect.target.finding.unmapped_status_code",
            "ecspect.target.finding.status_label" = common."ecspect.target.finding.status_label",
          }, one_of = source.incident_one_of,
          any_of = [["event.ecspect.user_relationships.assignee_ref"], ["event.ecspect.finding_context.assignee_group_ref"]],
          dependent_values = source.incident_other_label,
        }}},
      },
    },
  },
}

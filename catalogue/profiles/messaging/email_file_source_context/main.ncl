# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let email_source_component = import "email-source.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let files_component = import "files.ncl" in
let related_data_component = import "related-data.ncl" in
let urls_component = import "urls.ncl" in
let indicators_component = import "indicators.ncl" in
let enrichments_component = import "enrichments.ncl" in
let email_component = import "email.ncl" in
{
  "name" = "email_file_source_context",
  "classes" = ["email"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "messaging",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    email_source = email_source_component.fields,
    primary_subject = primary_subject_component.fields,
    files = files_component.fields,
    related_data = related_data_component.fields,
    urls = urls_component.fields,
    indicators = indicators_component.fields,
    enrichments = enrichments_component.fields,
    email = email_component.fields,
  },
  record_references = c.fields {
    email_source = email_source_component.record_references,
    files = files_component.record_references,
    indicators = indicators_component.record_references,
    enrichments = enrichments_component.record_references,
    email = email_component.record_references,
  },
  record_trees = email_component.record_trees,
}}

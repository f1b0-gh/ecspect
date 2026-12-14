# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../composition.ncl" in
let indicators_component = import "indicators.ncl" in
let email_component = import "email.ncl" in
let files_component = import "files.ncl" in
let urls_component = import "urls.ncl" in
let related_data_component = import "related-data.ncl" in
let enrichments_component = import "enrichments.ncl" in
{
  format_version = 1,
  fields = c.fields {
    indicators = indicators_component.fields,
    email = email_component.fields,
    files = files_component.fields,
    urls = urls_component.fields,
    related_data = related_data_component.fields,
    enrichments = enrichments_component.fields,
  },
  record_references = c.fields {
    indicators = indicators_component.record_references,
    email = email_component.record_references,
    files = files_component.record_references,
  },
  record_trees = email_component.record_trees,
}

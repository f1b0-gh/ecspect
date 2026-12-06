# Select with unclassified, observer_source_envelope and source_classification_context on the same event.
let c = import "../../library/composition.ncl" in
let source_device = import "../../library/catalogue/system-source-device.ncl" in
let selection = import "source-selection.ncl" in
(import "metadata.ncl") & {schema = {
  format_version = selection.format_version,
  fields = c.selected_fields "fields" [
    source_device,
    selection,
  ],
  record_references = source_device.record_references,
  variant = selection.variant,
}}

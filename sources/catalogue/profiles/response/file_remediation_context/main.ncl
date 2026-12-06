# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let remediation_command_component = import "remediation-command.ncl" in
let files_component = import "files.ncl" in
let urls_component = import "urls.ncl" in
{
  "name" = "file_remediation_context",
  "classes" = ["remediation"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    remediation_command = remediation_command_component.fields,
    files = files_component.fields,
    urls = urls_component.fields,
  },
  record_references = files_component.record_references,
}}

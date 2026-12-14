# Optional source presence does not invent clipboard content or a native identity.
let c = import "../../library/composition.ncl" in
let body = import "../../library/catalogue/clipboard-body.ncl" in
{fields = c.fields {
  "clipboard-body" = body.fields,
  "source-presence" = {
    "event.ecspect.clipboard.source_present" = {
      cardinality = "scalar",
      allowed_values = [true],
    },
  },
}}

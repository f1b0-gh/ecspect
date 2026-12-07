# Reserved activities can explicitly identify current and previous observations.
let prior = import "../unclassified/main.ncl" in
let donor = import "../../events/endpoint/service/services.ncl" in
let root = "event.ecspect.windows_service" in
let carrier = donor.fields."%{root}" in
let selected = {
  cardinality = carrier.cardinality,
  fields = {
    current_ref = carrier.fields.current_ref,
    previous_ref = carrier.fields.previous_ref,
  },
} in
let refs = {
  windows_service_current = donor.record_references.windows_service_current,
  windows_service_previous = donor.record_references.windows_service_previous,
} in
prior & {
  schema = {
    fields = {"%{root}" = selected},
    record_references = refs,
  },
}

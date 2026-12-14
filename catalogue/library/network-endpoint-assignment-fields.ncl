{
  "event.ecspect.network.source_destination_assignment_known" = { cardinality = "scalar" },
  "event.ecspect.network.initiator" = { cardinality = "scalar", allowed_values = ["unknown", "source", "destination"] },
  "event.ecspect.network.initiator_label" = { cardinality = "scalar" },
  "event.ecspect.network.unmapped_initiator_code" = { cardinality = "scalar", allowed_values = [99] },
}

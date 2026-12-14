{
  fields = import "network-endpoint-assignment-fields.ncl",
  not_together = [
    ["event.ecspect.network.initiator", "event.ecspect.network.unmapped_initiator_code"],
    ["event.ecspect.network.source_destination_assignment_known", "event.ecspect.network.unmapped_initiator_code"],
  ],
  value_variants = [{
    field = "event.ecspect.network.initiator",
    required = false,
    cases = {
      unknown = { fields = {
        "event.ecspect.network.source_destination_assignment_known" = { cardinality = "scalar", allowed_values = [false] },
      } },
      source = { fields = {
        "event.ecspect.network.source_destination_assignment_known" = { cardinality = "scalar", allowed_values = [true] },
      } },
      destination = { forbidden = ["event.ecspect.network.source_destination_assignment_known"] },
    },
  }],
}

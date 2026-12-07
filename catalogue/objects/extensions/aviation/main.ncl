{
  name = "aviation",
  instantiated_as = "aviation",
  roles = ["target"],
  fields = [
    {path = "event.ecspect.aviation.operator_ref", type = "keyword"},
    {path = "event.ecspect.aviation.destination_endpoint_ref", type = "keyword"},
  ],
}

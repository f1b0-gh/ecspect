{
  name = "aviation_aircraft",
  instantiated_as = "aircraft",
  within = ["aviation"],
  roles = ["target"],
  fields = [
    {path = "event.ecspect.aviation.aircraft.name_ref", type = "keyword"},
    {path = "event.ecspect.aviation.aircraft.serial_number_ref", type = "keyword"},
    {path = "event.ecspect.aviation.aircraft.uid_ref", type = "keyword"},
    {path = "event.ecspect.aviation.aircraft.alternate_uid_ref", type = "keyword"},
  ],
}

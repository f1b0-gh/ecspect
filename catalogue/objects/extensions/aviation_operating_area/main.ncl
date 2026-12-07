# Facts of the reported operating area; never the aircraft position or an inferred zone geometry.
{
  name = "aviation_operating_area",
  instantiated_as = "operating_area",
  within = ["aviation"],
  roles = ["target"],
  fields = [{path = "event.ecspect.aviation.operating_area.uas_count", type = "long"},
    {path = "event.ecspect.aviation.operating_area.location", type = "geo_point"},
    {path = "event.ecspect.aviation.operating_area.latitude_decimal", type = "keyword"},
    {path = "event.ecspect.aviation.operating_area.longitude_decimal", type = "keyword"},
  ],
}

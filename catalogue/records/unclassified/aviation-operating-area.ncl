# Shared optional singleton area. Known aviation contexts retain their own facts.
{
  fields = {
    "event.ecspect.aviation" = {cardinality = "scalar", fields = {
      operating_area = {cardinality = "scalar", fields = {
        uas_count = {cardinality = "scalar", minimum = 0},
        location = {cardinality = "scalar"},
        latitude_decimal = {cardinality = "scalar", max_length = 32766},
        longitude_decimal = {cardinality = "scalar", max_length = 32766},
      }},
    }},
  },
}

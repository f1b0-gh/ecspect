# Number of original event bytes stated by the source. Never recompute from
# normalized JSON or assume that raw_data retained its original wire encoding.
{ "event.ecspect.original.size" = { cardinality = "scalar", minimum = 0 } }

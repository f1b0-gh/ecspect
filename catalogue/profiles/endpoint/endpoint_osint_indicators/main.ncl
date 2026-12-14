{
  "name" = "endpoint_osint_indicators",
  "requirements" = {
    "format_version" = 1,
    "domain" = "endpoint",
  },
} & {schema = import "../../../library/profiles/osint-indicators/main.ncl"}

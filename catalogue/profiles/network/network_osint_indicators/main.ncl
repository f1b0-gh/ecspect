{
  "name" = "network_osint_indicators",
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = import "../../../library/profiles/osint-indicators/main.ncl"}

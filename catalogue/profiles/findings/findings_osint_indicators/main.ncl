{
  "name" = "findings_osint_indicators",
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = import "../../../library/profiles/osint-indicators/main.ncl"}

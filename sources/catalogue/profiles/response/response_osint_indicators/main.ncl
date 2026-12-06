{
  "name" = "response_osint_indicators",
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = import "../../../library/profiles/osint-indicators/main.ncl"}

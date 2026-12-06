{
  "name" = "identity_osint_indicators",
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = import "../../../library/profiles/osint-indicators/main.ncl"}

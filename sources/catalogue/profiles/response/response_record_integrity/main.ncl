# Explicit selected source context; validate the containing event and its links.
# Pinned OCSF 1.9.0 record_integrity profile; attestations remain optional.
{
  "name" = "response_record_integrity",
  "requirements" = {
    "format_version" = 1,
    "domain" = "response",
  },
} & {schema = import "../../../library/profiles/record-integrity.ncl"}

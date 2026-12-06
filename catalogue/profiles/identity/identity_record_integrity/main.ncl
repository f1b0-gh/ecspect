# Explicit selected source context; validate the containing event and its links.
# Pinned OCSF 1.9.0 record_integrity profile; attestations remain optional.
{
  "name" = "identity_record_integrity",
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = import "../../../library/profiles/record-integrity.ncl"}

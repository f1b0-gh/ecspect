let presence = import "../../../library/catalogue/finding-evidence-presence.ncl" in
{
  name = "finding_evidence_presence",
  classes = ["finding"],
  requirements = {format_version = 1, domain = "findings"},
  schema = {format_version = 1, fields = presence.fields},
}

let seed = import "ftp_activity_whois.ncl" in
{
  format_version = 1,
  id = "ocsf.ftp_activity.data_port",
  source = seed.source,
  routes = seed.routes,
  rules = [{
    operation = "identity_nonnegative_integer",
    source_field = "port",
    target_path = "event.ecspect.ftp.data_port",
    target_object = "objects/extensions/ftp_metadata",
    meaning = "Preserve the dynamic FTP data-transfer port in the pinned 0–65535 source domain. Keep it independent of the control, peer and proxy ports. Classified routes require the original FTP context and source activity. Reserved routes retain the reported port without assigning a classified activity.",
  }],
}

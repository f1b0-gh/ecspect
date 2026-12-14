{
  format_version = 2,
  version = "V20261206",
  predecessor = "V20261111",
  stage = "candidate",
  ecs = {
    version = "9.5.0",
    sha256 = "bc671f69376d43cf82fce42396ee6b5eb0237830022d2dd78584e7a9940066e4",
  },
  ocsf = {
    version = "1.10.0",
    sha256 = "66bfcbc7d92861b2c5614526317d73f389928747edbe420f4ff24bc43dc042ec",
  },
  alignment = "in_progress",
  notes = {
    summary = "Rehearse the published OCSF 1.10.0 upgrade against ECS 9.5.0.",
    scope = ["Apply the delivery scope and retain historical 1.9.0 identities."],
    changes = ["Add the DNS zone transfer class and inventory the new source paths."],
    compatibility = {status = "unassessed", detail = "Runtime and destination results are tracked per conversion and consumer."},
    migration = ["Rehearse both versions using upgradeplan.md and restore the previous release as a unit during rollback."],
    exceptions = [{
      scope = "Unmanned Systems and aviation-only shared attributes",
      disposition = "excluded",
      reason = "The delivery scope excludes these OCSF definitions.",
      impact = "Excluded source paths retain their reason in the audit.",
    }, {
      scope = "OCSF 1.10 conversion and destination qualification",
      disposition = "pending",
      reason = "Source-owner changes and new attributes require conversion and consumer replay.",
      impact = "Use the candidate in rehearsal until the release gates pass.",
    }],
  },
}

let base = import "main.before-reported-session-query.ncl" in
(std.record.remove "fields" base) & {
  fields = base.fields @ [
    {path = "ecspect.target.session.reported_uid", type = "keyword"},
    {path = "ecspect.target.session.reported_uid_alt", type = "keyword"},
    {path = "ecspect.target.session.reported_uuid", type = "keyword"},
    {path = "ecspect.target.session.reported_credential_uid", type = "keyword"},
  ],
}

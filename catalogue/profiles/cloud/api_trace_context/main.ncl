# Explicit selected source context; validate the containing event and its links.
# Pinned OCSF 1.9.0 trace profile: no required root trace/span; present source objects retain identity/times.
{
  "name" = "api_trace_context",
  "classes" = ["api_activity"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "cloud",
  },
} & {schema = import "../../../library/profiles/trace-context.ncl"}

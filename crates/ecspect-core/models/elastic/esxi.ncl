# Disposable bounded catalogue; no VRL or JSON Schema input.
let ecs = fun p k r m => {
  path = p, kind = k, required = r, many = m, scope = "ecs", values = [],
} in
{
  id = "esxi-authentication-elastic-experiment-v1",
  ecs_version = "9.5.0",
  custom_namespaces = ["esxi"],
  # Opaque provenance retained, NOT a claim of full OCSF equivalence.
  correspondences = {
    status = "candidate-unverified",
    ocsf = { version = "1.9.0", class_uid = 3002 },
    fixture = "esxi-hostd-login",
  },
  fields = [
    ecs "@timestamp" "date" true false,
    ecs "ecs.version" "keyword" true false,
    ecs "message" "match_only_text" true false,
    (ecs "event.kind" "keyword" true false) & { values | force = ["event"] },
    (ecs "event.category" "keyword" true true) & { values | force = ["authentication"] },
    (ecs "event.type" "keyword" true true) & { values | force = ["start"] },
    ecs "event.outcome" "keyword" true false,
    ecs "host.name" "keyword" true false,
    ecs "user.name" "keyword" true false,
    ecs "source.ip" "ip" true false,
    ecs "source.port" "long" false false,
    { path = "esxi.sub", kind = "keyword", scope = "custom", required = true, many = false },
    { path = "esxi.session_id", kind = "keyword", scope = "custom", required = true, many = false },
  ],
}

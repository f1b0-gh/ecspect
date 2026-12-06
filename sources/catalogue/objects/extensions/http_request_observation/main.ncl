let base = import "before-event-request-main.ncl" in
let candidate = import "../../../library/http-event-request-layout.ncl" in
candidate.extend_observation_object base

let definition = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let previous = (
let prior = import "before-reported-proxy-event-owners.ncl" in
let proxy = import "../../../library/reported-network-proxy-identity.ncl" in
let location = import "../../../library/reported-target-user-location.ncl" in
(std.record.remove "schema" prior) & {schema = location.extend_schema (proxy.schema prior.schema)}
) in
let helper = import "../../../library/network-file-actor-reported-fields.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-authorizations.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-fingerprint.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-configurations.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-sso-certificate.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factors.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-times.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-objects.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-hardware-owner.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-collections.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-components.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-ports.ncl" in
helper.extend_native previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-agent-policies.ncl" in
helper.extend_native previous

) in
let new = import "../../../library/network-file-reported-context.ncl" in
new.extend_schema previous

) in
let extend = import "../../../library/network-file-reported-tls.ncl" in
extend previous

) in
let extend = import "../../../library/network-file-reported-load-balancer.ncl" in
extend previous

) in
let extend = import "../../../library/network-file-reported-message-context.ncl" in
extend previous

) in
let extend = import "../../../library/reported-actor-device.ncl" in
extend false true previous

) in
let extend = import "../../../library/reported-scalar-fields.ncl" in
extend ["file_hosting"] previous

) in
let extend = import "../../../library/reported-observations.ncl" in
extend ["updated_web_resources","web_resources_result"] previous

) in
let extend = import "../../../library/reported-class-codes.ncl" in
extend ["file_hosting"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

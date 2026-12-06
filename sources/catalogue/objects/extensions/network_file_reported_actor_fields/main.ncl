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
let helper = import "../../../library/network-file-actor-reported-fields.ncl" in
helper.object
) in
let helper = import "../../../library/network-file-actor-idp-authorizations.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-fingerprint.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-configurations.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-sso-certificate.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factors.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-times.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-objects.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-hardware-owner.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-collections.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-components.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-ports.ncl" in
helper.extend_object previous
) in
let helper = import "../../../library/network-file-actor-idp-factor-device-agent-policies.ncl" in
helper.extend_object previous

) in
std.record.remove "instantiated_as" previous & {instantiated_as = "actor_observation"}

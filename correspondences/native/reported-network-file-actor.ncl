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
{"format_version"=1,"fresh_records"={"id"="reported_network_file_actor","meaning"="Preserve session facts and the structured client Application identity in the original Actor occurrence. Keep uncovered source fields explicit in the projection receipt.","records"={"booleans"=[{"source"="session.is_remote","target"="session.is_remote"},{"source"="session.is_vpn","target"="session.is_vpn"},{"source"="session.is_mfa","target"="session.mfa_used"}],"fields"=[{"source"="session.issuer","target"="session.issuer"},{"source"="session.terminal","target"="session.terminal"},{"source"="session.expiration_reason","target"="session.expiration_reason"}],"linked_records"=[{"binding"="actor_application_ref","fields"=[{"source"="uid","target"="id"},{"source"="name","target"="name"}],"inline_reference"={"select_named_target"=true,"source"="event.ecspect.actor_observation.application_ref"},"scope"=["ecspect.context.role","application"],"source"="application","source_record"="application","target_collection"="entity.target"}],"require_source"=true,"root_reference"={"binding"="event_actor_observation","field"="ecspect.target.event.actor_observation_ref"},"source_object"="actor","source_path"=["actor"],"source_presence"="validate_source","target_collection"="event.ecspect.actor_observation"}},"id"="ocsf.network_file_activity.reported_actor","routes"=[{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[1],"target"={"activity"="upload","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[2],"target"={"activity"="download","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[3],"target"={"activity"="update","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[4],"target"={"activity"="delete","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[5],"target"={"activity"="rename","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[6],"target"={"activity"="copy","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[7],"target"={"activity"="move","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[8],"target"={"activity"="restore","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[9],"target"={"activity"="preview","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[10],"target"={"activity"="lock","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[11],"target"={"activity"="unlock","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[12],"target"={"activity"="share","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[13],"target"={"activity"="unshare","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[14],"target"={"activity"="open","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[15],"target"={"activity"="sync_enable","definition"="events/data/content","kind"="event","profiles"=[]}},{"context"=[{"path"="network.protocol","predicate"="nonempty_text"}],"source_activities"=[16],"target"={"activity"="sync_disable","definition"="events/data/content","kind"="event","profiles"=[]}},{"source_activities"=[0,99],"target"={"definition"="records/unclassified","kind"="record"}}],"rules"=[],"source"={"class"="network_file_activity","class_uid"=4010,"nickel_sha256"="b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee","version"="1.9.0"}}
) in
let helper = import "../../catalogue/library/network-file-actor-reported-fields.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-authorizations.ncl" in
helper.extend_projection previous (import "../library/authorization-records.ncl")
) in
let helper = import "../../catalogue/library/network-file-actor-idp-fingerprint.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-configurations.ncl" in
helper.extend_projection previous
) in
let domains = import "../../catalogue/library/network-file-actor-integer-domains.ncl" in
domains previous
) in
let helper = import "../../catalogue/library/network-file-actor-sso-certificate.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factors.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-times.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-objects.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-hardware-owner.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-collections.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-components.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-ports.ncl" in
helper.extend_projection previous
) in
let helper = import "../../catalogue/library/network-file-actor-idp-factor-device-agent-policies.ncl" in
helper.extend_projection previous

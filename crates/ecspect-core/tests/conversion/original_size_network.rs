//! Authored route and context oracles, separate from executable Nickel declarations.
use super::*;
const CASES: &[(&str, u64, &str)] = &[
    (
        "api_activity",
        6003,
        "1:api_activity/create,2:api_activity/read,3:api_activity/update,4:api_activity/delete",
    ),
    (
        "network_activity",
        4001,
        "1:network/connection_open,2:network/connection_close,3:network/connection_reset,4:network/connection_fail,5:network/connection_refuse,6:network/traffic,7:network/listen",
    ),
    (
        "dns_activity",
        4003,
        "1:dns/query,2:dns/response,6:dns/traffic",
    ),
    (
        "dhcp_activity",
        4004,
        "1:network/protocol_exchange,2:network/protocol_exchange,3:network/protocol_exchange,4:network/protocol_exchange,5:network/protocol_exchange,6:network/protocol_exchange,7:network/protocol_exchange,8:network/protocol_exchange,9:network/lease_expire",
    ),
    (
        "rdp_activity",
        4005,
        "1:network/protocol_exchange,2:network/protocol_exchange,3:network/protocol_exchange,4:network/protocol_exchange,5:network/handshake,6:network/traffic,7:network/connection_close,8:network/connection_resume",
    ),
    (
        "ssh_activity",
        4007,
        "1:network/connection_open,2:network/connection_close,3:network/connection_reset,4:network/connection_fail,5:network/connection_refuse,6:network/traffic,7:network/listen",
    ),
    (
        "ntp_activity",
        4013,
        "1:network/protocol_exchange,2:network/protocol_exchange,3:network/protocol_exchange,4:network/protocol_exchange,5:network/protocol_exchange,6:network/protocol_exchange,7:network/protocol_exchange",
    ),
    (
        "tunnel_activity",
        4014,
        "1:network/connection_open,2:network/connection_close,3:network/connection_renew",
    ),
    (
        "http_activity",
        4002,
        "1:http/request,2:http/request,3:http/request,4:http/request,5:http/request,6:http/request,7:http/request,8:http/request,9:http/request,10:http/request,11:http/request,12:http/request,13:http/request,14:http/request,15:http/request,16:http/request,17:http/request,18:http/request,19:http/request,20:http/request,21:http/request,22:http/request,23:http/request,24:http/request,25:http/request,26:http/request,27:http/request,28:http/request,29:http/request,30:http/request,31:http/request,32:http/request,33:http/request,34:http/request,35:http/request,36:http/request,37:http/request,38:http/request,39:http/request,40:http/request",
    ),
];
// OCSF activity captions paired with registered HTTP method spellings, explicitly reviewed.
// https://www.iana.org/assignments/http-methods/http-methods.xhtml (2026-11-20).
const METHODS: &[&str] = &[
    "CONNECT",
    "DELETE",
    "GET",
    "HEAD",
    "OPTIONS",
    "POST",
    "PUT",
    "TRACE",
    "PATCH",
    "ACL",
    "BASELINE-CONTROL",
    "BIND",
    "CHECKIN",
    "CHECKOUT",
    "COPY",
    "LABEL",
    "LINK",
    "LOCK",
    "MERGE",
    "MKACTIVITY",
    "MKCALENDAR",
    "MKCOL",
    "MKREDIRECTREF",
    "MKWORKSPACE",
    "MOVE",
    "ORDERPATCH",
    "PRI",
    "PROPFIND",
    "PROPPATCH",
    "QUERY",
    "REBIND",
    "REPORT",
    "SEARCH",
    "UNBIND",
    "UNCHECKOUT",
    "UNLINK",
    "UNLOCK",
    "UPDATE",
    "UPDATEREDIRECTREF",
    "VERSION-CONTROL",
];
fn context(source: &str, activity: u64, class: &str, action: &str) -> Value {
    let mut v = json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"kind":"event","dataset":"qualification.original_size.network_cloud"}});
    if matches!(activity, 0 | 99) {
        v["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
        return v;
    }
    v["ecspect"] = json!({"class":class,"activity":action});
    v["event"]["category"] = json!([if class == "api_activity" {
        "api"
    } else if class == "http" {
        "web"
    } else {
        "network"
    }]);
    if class == "network" {
        v["source"] = json!({"ip":"192.0.2.20"});
    }
    if source == "api_activity" {
        v["source"] = json!({"ip":"192.0.2.10"});
        v["event"]["action"] = json!(format!("provider.{action}_resource"));
        return v;
    }
    v["network"]["protocol"] = json!(match source {
        "dns_activity" => "dns",
        "dhcp_activity" => "dhcp",
        "rdp_activity" => "rdp",
        "ssh_activity" => "ssh",
        "ntp_activity" => "ntp",
        "http_activity" => "http",
        "tunnel_activity" => "ipsec",
        _ => "independently-observed-protocol",
    });
    let index = activity as usize - 1;
    match source {
        "http_activity" => {
            v["http"]["request"]["method"] = json!(METHODS[index]);
            v["event"]["action"] = json!("http_request");
        }
        "dhcp_activity" => {
            v["event"]["action"] = json!(
                [
                    "discover", "offer", "request", "decline", "ack", "nak", "release", "inform",
                    "expire"
                ][index]
            )
        }
        "rdp_activity" => {
            v["event"]["action"] = json!(
                [
                    "initial_request",
                    "initial_response",
                    "connect_request",
                    "connect_response",
                    "tls_handshake",
                    "traffic",
                    "disconnect",
                    "reconnect"
                ][index]
            )
        }
        "ntp_activity" => {
            v["event"]["action"] = json!(
                [
                    "symmetric_active_exchange",
                    "symmetric_passive_response",
                    "client_synchronization",
                    "server_response",
                    "broadcast",
                    "control",
                    "private_use_case"
                ][index]
            )
        }
        "dns_activity" if class == "dns" && matches!(activity, 1 | 2) => {
            v["dns"] = json!({"question":{"name":"example.test","type":"A"},"type":if activity==1 {"query"} else {"answer"}});
        }
        _ => {}
    }
    v
}
fn negatives(
    source: &str,
    activity: u64,
    class: &str,
    base: &Value,
) -> Result<Vec<(Value, &'static str)>, Error> {
    if matches!(activity, 0 | 99) {
        return Ok(Vec::new());
    }
    let mut fields: Vec<(&str, bool)> = if source == "api_activity" {
        vec![("event.action", false)]
    } else {
        vec![(
            "network.protocol",
            !matches!(source, "network_activity" | "tunnel_activity"),
        )]
    };
    if source == "http_activity" {
        fields.extend([("http.request.method", true), ("event.action", false)]);
    }
    if matches!(source, "dhcp_activity" | "rdp_activity" | "ntp_activity") {
        fields.push(("event.action", true));
    }
    let mut results = Vec::new();
    for (field, exact) in fields {
        let (parent, key) = field
            .rsplit_once('.')
            .ok_or_else(|| Error::Invalid("fixture field".into()))?;
        let pointer = format!("/{}", parent.replace('.', "/"));
        for value in [None, Some(json!(if exact { "__different" } else { "" }))] {
            let mut bad = base.clone();
            let object = bad
                .pointer_mut(&pointer)
                .and_then(Value::as_object_mut)
                .ok_or_else(|| Error::Invalid("fixture parent".into()))?;
            if let Some(value) = value {
                object.insert(key.into(), value);
            } else {
                object.remove(key);
            }
            results.push((bad, "context_requirement"));
        }
    }
    if source == "api_activity" || class == "network" {
        let mut bad = base.clone();
        bad.as_object_mut()
            .ok_or_else(|| Error::Invalid("fixture root".into()))?
            .remove("source");
        results.push((bad, "target_invalid"));
    }
    Ok(results)
}
fn expected_extra(source: &str) -> usize {
    match source {
        "api_activity" => 12,
        "network_activity" | "ssh_activity" => 21,
        "http_activity" => 240,
        "dns_activity" => 6,
        "tunnel_activity" => 9,
        "dhcp_activity" => 45,
        "rdp_activity" => 40,
        "ntp_activity" => 35,
        _ => 0,
    }
}
#[test]
#[ignore = "explicit maintained cloud/network size campaign; independent contexts and guards"]
fn maintained_network_cloud_original_size_routes_and_context_guards() -> Result<(), Error> {
    super::original_size_cases::run(
        CASES,
        "ECSPECT_NETWORK_SIZE_CLASS",
        "ECSPECT_NETWORK_SIZE_WITNESS",
        context,
        negatives,
        expected_extra,
    )
}

#[test]
#[ignore = "maintained unmapped campaign with independent contexts and explicit root"]
fn maintained_network_cloud_unmapped_routes_and_contexts() -> Result<(), Error> {
    super::unmapped_family::run_events("network_cloud", CASES, context, negatives, expected_extra)
}

#[test]
#[ignore = "maintained count campaign with independent contexts and explicit root"]
fn maintained_network_cloud_count_routes_and_contexts() -> Result<(), Error> {
    super::count_family::run_events("network_cloud", CASES, context, negatives, expected_extra)
}

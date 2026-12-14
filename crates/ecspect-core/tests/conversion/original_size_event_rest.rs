//! Independent oracles for findings, data, messaging and response byte-size contexts.
use super::*;
const CASES: &[(&str, u64, &str)] = &[
    (
        "security_finding",
        2001,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "vulnerability_finding",
        2002,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "compliance_finding",
        2003,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "detection_finding",
        2004,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "incident_finding",
        2005,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "data_security_finding",
        2006,
        "1:finding/open,2:finding/update,3:finding/close,4:finding/suppress",
    ),
    (
        "application_security_posture_finding",
        2007,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "iam_analysis_finding",
        2008,
        "1:finding/open,2:finding/update,3:finding/close",
    ),
    (
        "scan_activity",
        6007,
        "1:scan/start,2:scan/complete,3:scan/cancel,4:scan/duration_violation,5:scan/pause_violation,6:scan/fail,7:scan/pause,8:scan/resume,9:scan/restart,10:scan/delay",
    ),
    (
        "ftp_activity",
        4008,
        "1:content/upload,2:content/download,3:content/poll,4:content/delete,5:content/rename,6:content/list",
    ),
    (
        "network_file_activity",
        4010,
        "1:content/upload,2:content/download,3:content/update,4:content/delete,5:content/rename,6:content/copy,7:content/move,8:content/restore,9:content/preview,10:content/lock,11:content/unlock,12:content/share,13:content/unshare,14:content/open,15:content/sync_enable,16:content/sync_disable",
    ),
    (
        "web_resources_activity",
        6001,
        "1:content/create,2:content/read,3:content/update,4:content/delete,5:content/search,6:content/import,7:content/export,8:content/share",
    ),
    (
        "datastore_activity",
        6005,
        "1:datastore/read,2:datastore/update,3:datastore/connect,4:datastore/query,5:datastore/write,6:datastore/create,7:datastore/delete,8:datastore/list,9:datastore/encrypt,10:datastore/decrypt",
    ),
    (
        "file_hosting",
        6006,
        "1:content/upload,2:content/download,3:content/update,4:content/delete,5:content/rename,6:content/copy,7:content/move,8:content/restore,9:content/preview,10:content/lock,11:content/unlock,12:content/share,13:content/unshare,14:content/open,15:content/sync_enable,16:content/sync_disable,17:content/access_check",
    ),
    (
        "email_activity",
        4009,
        "1:email/send,2:email/receive,3:email/scan,4:email/trace,5:email/relay",
    ),
    (
        "email_file_activity",
        4011,
        "1:email/send,2:email/receive,3:email/scan",
    ),
    (
        "email_url_activity",
        4012,
        "1:email/send,2:email/receive,3:email/scan",
    ),
    (
        "remediation_activity",
        7001,
        "1:remediation/isolate,2:remediation/evict,3:remediation/restore,4:remediation/harden,5:remediation/detect,6:remediation/deceive",
    ),
    (
        "file_remediation_activity",
        7002,
        "1:remediation/isolate,2:remediation/evict,3:remediation/restore,4:remediation/harden,5:remediation/detect,6:remediation/deceive",
    ),
    (
        "process_remediation_activity",
        7003,
        "1:remediation/isolate,2:remediation/evict,3:remediation/restore,4:remediation/harden,5:remediation/detect,6:remediation/deceive",
    ),
    (
        "network_remediation_activity",
        7004,
        "1:remediation/isolate,2:remediation/evict,3:remediation/restore,4:remediation/harden,5:remediation/detect,6:remediation/deceive",
    ),
];
fn context(source: &str, activity: u64, class: &str, action: &str) -> Value {
    let mut v = json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"kind":"event","dataset":"qualification.original_size.event_rest"}});
    if matches!(activity, 0 | 99) {
        v["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"}else{"unsupported"}}]);
        return v;
    }
    v["ecspect"] = json!({"class":class,"activity":action});
    v["event"]["category"] = json!([match class {
        "finding" =>
            if source == "vulnerability_finding" {
                "vulnerability"
            } else if matches!(
                source,
                "security_finding" | "detection_finding" | "incident_finding"
            ) {
                "intrusion_detection"
            } else {
                "configuration"
            },
        "scan" => "vulnerability",
        "content" =>
            if source == "web_resources_activity" {
                "web"
            } else {
                "file"
            },
        "datastore" => "database",
        "email" => "email",
        _ => "configuration",
    }]);
    match class {
        "finding" => {
            v["entity"] = json!({"id":"independent-finding","sub_type":source});
            v["event"]["ecspect"]["finding_context"]["source_family"] = json!(match source {
                "security_finding" => "legacy",
                "incident_finding" => "incident",
                _ => "primary",
            });
            if source == "security_finding" {
                v["entity"]["display_name"] = json!("independent legacy finding");
            }
        }
        "scan" => v["entity"] = json!({"id":"independent-scan"}),
        "content" => {
            if source == "web_resources_activity" {
                v["url"] = json!({"full":"https://example.test/observed-resource"});
            } else {
                v["file"] = json!({"name":"observed-content.txt","path":"/observed/content.txt"});
            }
            if source == "ftp_activity" {
                v["network"]["protocol"] = json!("ftp");
                v["event"]["action"] = json!(format!("observed_ftp_{action}"));
            }
            if source == "network_file_activity" {
                v["network"]["protocol"] = json!("independently-observed-protocol");
            }
        }
        "datastore" => {
            v["source"] = json!({"ip":"192.0.2.10"});
            v["entity"]["target"] = json!([{
                "name":"independently-observed-database",
                "ecspect":{
                    "context":{"role":"database"},
                    "resource":{"source_kind":"database","unmapped_type_code":0}
                }
            }]);
            v["ecspect"]["target"]["resource_context"] = json!({
                "layout":"scoped","database_ref":"/entity/target/0"
            });
        }
        "email" => {
            v["email"] = json!({"subject":"independently observed subject"});
            let kind = match source {
                "email_file_activity" => "file",
                "email_url_activity" => "url",
                _ => "message",
            };
            v["ecspect"]["target"]["email_source"] = json!({"source_class":kind});
            if kind == "file" {
                v["file"] = json!({"name":"observed-attachment.txt"});
                v["ecspect"]["target"]["email_source"]["file_ref"] = json!("/file");
            }
            if kind == "url" {
                v["url"] = json!({"full":"https://example.test/observed-link"});
                v["ecspect"]["target"]["email_source"]["url_ref"] = json!("/url");
            }
        }
        "remediation" => match source {
            "file_remediation_activity" => {
                v["file"] = json!({"name":"independently-affected-file"})
            }
            "process_remediation_activity" => {
                v["process"] = json!({"pid":42,"entity_id":"independently-affected-process"})
            }
            "network_remediation_activity" => v["source"] = json!({"ip":"192.0.2.20"}),
            _ => v["entity"]["target"] = json!([{"name":"independently-affected-resource"}]),
        },
        _ => {}
    }
    v
}
fn remove(v: &mut Value, path: &str) -> Result<(), Error> {
    let (parent, key) = path
        .rsplit_once('/')
        .ok_or_else(|| Error::Invalid("test pointer".into()))?;
    v.pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid("test parent".into()))?
        .remove(key);
    Ok(())
}
fn absent(
    base: &Value,
    path: &str,
    code: &'static str,
    bads: &mut Vec<(Value, &'static str)>,
) -> Result<(), Error> {
    let mut bad = base.clone();
    remove(&mut bad, path)?;
    bads.push((bad, code));
    Ok(())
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
    let mut bads = Vec::new();
    let guards: &[(&str, &str)] = if class == "finding" {
        &[("/entity/sub_type", "wrong_finding_subtype")]
    } else if source == "ftp_activity" {
        &[("/network/protocol", "other"), ("/event/action", "")]
    } else if source == "network_file_activity" {
        &[("/network/protocol", "")]
    } else {
        &[]
    };
    for (path, wrong) in guards {
        absent(base, path, "context_requirement", &mut bads)?;
        let mut bad = base.clone();
        *bad.pointer_mut(path)
            .ok_or_else(|| Error::Invalid("test guard".into()))? = json!(wrong);
        bads.push((bad, "context_requirement"));
    }
    if class == "finding" {
        absent(
            base,
            "/event/ecspect/finding_context/source_family",
            "target_invalid",
            &mut bads,
        )?;
        let mut bad = base.clone();
        bad["event"]["ecspect"]["finding_context"]["source_family"] =
            json!(if source == "security_finding" {
                "primary"
            } else {
                "legacy"
            });
        bads.push((bad, "target_invalid"));
        if source != "incident_finding" {
            absent(base, "/entity/id", "target_invalid", &mut bads)?;
        }
        if source == "security_finding" {
            absent(base, "/entity/display_name", "target_invalid", &mut bads)?;
        }
    }
    let subject = match class {
        "scan" => Some("/entity"),
        "content" => Some(if source == "web_resources_activity" {
            "/url"
        } else {
            "/file"
        }),
        "datastore" => Some("/source"),
        "email" => Some(match source {
            "email_file_activity" => "/file",
            "email_url_activity" => "/url",
            _ => "/email",
        }),
        "remediation" => Some(match source {
            "file_remediation_activity" => "/file",
            "process_remediation_activity" => "/process",
            "network_remediation_activity" => "/source",
            _ => "/entity/target",
        }),
        _ => None,
    };
    if let Some(path) = subject {
        absent(base, path, "target_invalid", &mut bads)?;
    }
    if class == "datastore" {
        absent(base, "/entity/target", "target_invalid", &mut bads)?;
        absent(
            base,
            "/ecspect/target/resource_context",
            "target_invalid",
            &mut bads,
        )?;
        let mut bad = base.clone();
        bad["ecspect"]["target"]["resource_context"]["database_ref"] = json!("/source");
        bads.push((bad, "target_invalid"));
    }
    if class == "email" {
        absent(
            base,
            "/ecspect/target/email_source",
            "target_invalid",
            &mut bads,
        )?;
        absent(
            base,
            "/ecspect/target/email_source/source_class",
            "target_invalid",
            &mut bads,
        )?;
        let mut bad = base.clone();
        bad["ecspect"]["target"]["email_source"]["source_class"] =
            json!(if source == "email_activity" {
                "file"
            } else {
                "message"
            });
        bads.push((bad, "target_invalid"));
        let key = match source {
            "email_file_activity" => Some("file_ref"),
            "email_url_activity" => Some("url_ref"),
            _ => None,
        };
        if let Some(key) = key {
            absent(
                base,
                &format!("/ecspect/target/email_source/{key}"),
                "target_invalid",
                &mut bads,
            )?;
            let mut bad = base.clone();
            bad["ecspect"]["target"]["email_source"][key] = json!("/email");
            bads.push((bad, "target_invalid"));
        }
    }
    Ok(bads)
}
fn extra(source: &str) -> usize {
    match source {
        "security_finding" => 18,
        "incident_finding" => 12,
        "data_security_finding" => 20,
        "vulnerability_finding"
        | "compliance_finding"
        | "detection_finding"
        | "application_security_posture_finding"
        | "iam_analysis_finding" => 15,
        "scan_activity" => 10,
        "ftp_activity" => 30,
        "network_file_activity" => 48,
        "web_resources_activity" => 8,
        "datastore_activity" => 40,
        "file_hosting" => 17,
        "email_activity" => 20,
        "email_file_activity" | "email_url_activity" => 18,
        _ => 6,
    }
}
#[test]
#[ignore = "explicit maintained findings/data/messaging/response size campaign"]
fn maintained_remaining_event_original_size_routes_and_subjects() -> Result<(), Error> {
    super::original_size_cases::run(
        CASES,
        "ECSPECT_EVENT_REST_SIZE_CLASS",
        "ECSPECT_EVENT_REST_SIZE_WITNESS",
        context,
        negatives,
        extra,
    )
}

#[test]
#[ignore = "maintained unmapped campaign with independent contexts and explicit root"]
fn maintained_event_rest_unmapped_routes_and_contexts() -> Result<(), Error> {
    super::unmapped_family::run_events("event_rest", CASES, context, negatives, extra)
}

#[test]
#[ignore = "maintained count campaign with independent contexts and explicit root"]
fn maintained_event_rest_count_routes_and_contexts() -> Result<(), Error> {
    super::count_family::run_events("event_rest", CASES, context, negatives, extra)
}

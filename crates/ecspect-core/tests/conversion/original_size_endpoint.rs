//! Authored endpoint routes and independent subjects, never loaded from declarations.
use super::*;
const CASES: &[(&str, u64, &str)] = &[
    (
        "file_activity",
        1001,
        "1:file/create,2:file/read,3:file/write,4:file/delete,5:file/rename,6:file/attribute_change,7:file/security_change,8:file/attribute_read,9:file/security_read,10:file/encrypt,11:file/decrypt,12:file/mount,13:file/unmount,14:file/open",
    ),
    (
        "kernel_extension_activity",
        1002,
        "1:kernel/driver_load,2:kernel/driver_unload",
    ),
    (
        "kernel_activity",
        1003,
        "1:kernel/create,2:kernel/read,3:kernel/delete,4:kernel/invoke",
    ),
    (
        "memory_activity",
        1004,
        "1:memory/page_allocate,2:memory/page_modify,3:memory/page_delete,4:memory/buffer_overflow,5:memory/dep_disable,6:memory/dep_enable,7:memory/read,8:memory/write,9:memory/map",
    ),
    (
        "module_activity",
        1005,
        "1:module/load,2:module/unload,3:module/invoke",
    ),
    (
        "scheduled_job_activity",
        1006,
        "1:scheduled_job/create,2:scheduled_job/update,3:scheduled_job/delete,4:scheduled_job/enable,5:scheduled_job/disable,6:scheduled_job/trigger",
    ),
    (
        "process_activity",
        1007,
        "1:process/create,2:process/terminate,3:process/handle_open,4:process/inject,5:process/user_id_change",
    ),
    (
        "event_log_actvity",
        1008,
        "1:event_log/clear,2:event_log/delete,3:event_log/export,4:event_log/archive,5:event_log/rotate,6:event_log/start,7:event_log/stop,8:event_log/restart,9:event_log/enable,10:event_log/disable",
    ),
    ("script_activity", 1009, "1:script/execute"),
    (
        "peripheral_activity",
        1010,
        "1:peripheral/connect,2:peripheral/disconnect,3:peripheral/enable,4:peripheral/disable,5:peripheral/eject",
    ),
    (
        "device_power_state_activity",
        1011,
        "1:device_power/power_on,2:device_power/power_off,3:device_power/sleep,4:device_power/hibernate,5:device_power/reboot,6:device_power/wake",
    ),
    (
        "clipboard_activity",
        1012,
        "1:clipboard/read,2:clipboard/write,3:clipboard/clear",
    ),
    (
        "smb_activity",
        4006,
        "1:file/replace_or_create,2:file/open,3:file/create,4:file/open_or_create,5:file/overwrite,6:file/overwrite_or_create",
    ),
    (
        "application_lifecycle",
        6002,
        "1:application/install,2:application/remove,3:application/start,4:application/stop,5:application/restart,6:application/enable,7:application/disable,8:application/update",
    ),
    (
        "application_error",
        6008,
        "1:application/error,2:application/translation_error",
    ),
    (
        "win/registry_key_activity",
        201001,
        "1:registry/create,2:registry/read,3:registry/write,4:registry/delete,5:registry/rename,6:registry/security_change,7:registry/restore,8:registry/import,9:registry/export",
    ),
    (
        "win/registry_value_activity",
        201002,
        "1:registry/read,2:registry/write,3:registry/write,4:registry/delete",
    ),
    (
        "win/windows_service_activity",
        201004,
        "1:service/create,2:service/update,3:service/start,4:service/stop,5:service/pause,6:service/resume,7:service/delete",
    ),
];
fn context(source: &str, activity: u64, class: &str, action: &str) -> Value {
    let mut v = json!({"@timestamp":"2026-11-20T12:00:00Z","event":{"kind":"event","dataset":"qualification.original_size.endpoint"}});
    if matches!(activity, 0 | 99) {
        v["ecspect"]["normalization"]["unmapped"] = json!([{"source_field":"activity_id","reason":if activity==0 {"unknown_value"} else {"unsupported"}}]);
        return v;
    }
    v["ecspect"] = json!({"class":class,"activity":action});
    v["event"]["category"] = json!([match class {
        "file" => "file",
        "registry" => "registry",
        "device_power" | "peripheral" => "host",
        "module" => "library",
        "application" => "package",
        "event_log" | "service" => "configuration",
        _ => "process",
    }]);
    match class {
        "file" | "kernel" => {
            v["file"] =
                json!({"name":"independent-subject.bin","path":"/observed/independent-subject.bin"})
        }
        "memory" | "process" => v["process"] = json!({"entity_id":"independent-process","pid":42}),
        "module" => v["ecspect"]["target"]["module"] = json!({"function_name":"observed_entry"}),
        "scheduled_job" | "event_log" | "peripheral" => {
            v["entity"] = json!({"name":"independent-subject"})
        }
        "device_power" => v["host"] = json!({"name":"independent-host"}),
        "script" => {
            v["ecspect"]["target"]["script"] = json!({"content":"observed script content","unmapped_type_code":99,"type_label":"independent_script_language"})
        }
        "registry" => v["registry"] = json!({"hive":"HKLM","key":"Software\\Example"}),
        "service" => {
            v["service"] = json!({"name":"independent-service"});
            v["ecspect"]["target"]["service"] = json!({"command_line":"C:\\Example\\service.exe"});
        }
        "application" => v["package"] = json!({"name":"independent-application"}),
        "clipboard" => v["process"] = json!({"pid":42}),
        _ => {}
    }
    match source {
        "smb_activity" => {
            v["network"]["protocol"] = json!("smb");
            v["event"]["action"] = json!(format!("smb_{action}"));
        }
        "win/registry_key_activity" => {
            v["event"]["action"] = json!(format!(
                "registry_key_{}",
                [
                    "create",
                    "read",
                    "modify",
                    "delete",
                    "rename",
                    "set_security",
                    "restore",
                    "import",
                    "export"
                ][activity as usize - 1]
            ))
        }
        "win/registry_value_activity" => {
            v["event"]["action"] = json!(format!(
                "registry_value_{}",
                ["get", "set", "modify", "delete"][activity as usize - 1]
            ));
            // An empty name is an observed unnamed value, not a missing field.
            v["registry"]["value"] = json!(if activity == 2 { "" } else { "ObservedValue" });
        }
        "application_error" => {
            v["error"]["message"] = json!("independent producer error");
            v["event"]["original"] = json!("independent original error event");
        }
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
    let fields: &[(&str, &str)] = match source {
        "smb_activity" => &[("/network/protocol", "other"), ("/event/action", "")],
        "win/registry_key_activity" | "win/registry_value_activity" => {
            &[("/event/action", "different_action")]
        }
        "win/windows_service_activity" => &[("/service/name", "")],
        _ => &[],
    };
    for (field, wrong) in fields {
        let mut missing = base.clone();
        remove(&mut missing, field)?;
        bads.push((missing, "context_requirement"));
        let mut wrong_value = base.clone();
        *wrong_value
            .pointer_mut(field)
            .ok_or_else(|| Error::Invalid("test field".into()))? = json!(wrong);
        bads.push((wrong_value, "context_requirement"));
    }
    let subject = match class {
        "file" | "kernel" => Some("/file"),
        "process" | "memory" => Some("/process"),
        "module" => Some("/ecspect/target/module"),
        "script" => Some("/ecspect/target/script"),
        "scheduled_job" | "event_log" | "peripheral" => Some("/entity"),
        "device_power" => Some("/host"),
        "registry" => Some("/registry"),
        "service" => Some("/ecspect/target/service"),
        _ => None,
    };
    if let Some(path) = subject {
        let mut bad = base.clone();
        remove(&mut bad, path)?;
        bads.push((bad, "target_invalid"));
    }
    if source == "script_activity" {
        let mut bad = base.clone();
        remove(&mut bad, "/ecspect/target/script/type_label")?;
        bads.push((bad, "target_invalid"));
    }
    if source == "win/registry_value_activity" {
        for value in [None, Some(json!(null)), Some(json!(42)), Some(json!([]))] {
            let mut bad = base.clone();
            if let Some(value) = value {
                bad["registry"]["value"] = value;
            } else {
                remove(&mut bad, "/registry/value")?;
            }
            bads.push((bad, "target_invalid"));
        }
    }
    Ok(bads)
}
fn expected_extra(source: &str) -> usize {
    match source {
        "file_activity" => 14,
        "kernel_extension_activity" => 2,
        "kernel_activity" => 4,
        "memory_activity" => 9,
        "module_activity" => 3,
        "scheduled_job_activity" => 6,
        "process_activity" => 5,
        "event_log_actvity" => 10,
        "script_activity" => 2,
        "peripheral_activity" => 5,
        "device_power_state_activity" => 6,
        "smb_activity" => 30,
        "win/registry_key_activity" => 27,
        "win/registry_value_activity" => 28,
        "win/windows_service_activity" => 21,
        _ => 0,
    }
}
#[test]
#[ignore = "explicit maintained endpoint size campaign; independent subject and route witnesses"]
fn maintained_endpoint_original_size_routes_and_subjects() -> Result<(), Error> {
    super::original_size_cases::run(
        CASES,
        "ECSPECT_ENDPOINT_SIZE_CLASS",
        "ECSPECT_ENDPOINT_SIZE_WITNESS",
        context,
        negatives,
        expected_extra,
    )
}

#[test]
#[ignore = "maintained unmapped campaign with independent contexts and explicit root"]
fn maintained_endpoint_unmapped_routes_and_contexts() -> Result<(), Error> {
    super::unmapped_family::run_events("endpoint", CASES, context, negatives, expected_extra)
}

#[test]
#[ignore = "maintained count campaign with independent contexts and explicit root"]
fn maintained_endpoint_count_routes_and_contexts() -> Result<(), Error> {
    super::count_family::run_events("endpoint", CASES, context, negatives, expected_extra)
}

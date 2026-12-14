//! Derived UTF-8 CSV exports. Nickel remains the maintained source of truth.
use crate::Error;
use serde_json::Value;
use std::{collections::BTreeMap, io::Write};

fn record(writer: &mut impl Write, cells: &[&str]) -> Result<(), Error> {
    for (index, cell) in cells.iter().enumerate() {
        if index != 0 {
            writer.write_all(b",")?;
        }
        writer.write_all(b"\"")?;
        for (part_index, part) in cell.split('"').enumerate() {
            if part_index != 0 {
                writer.write_all(b"\"\"")?;
            }
            writer.write_all(part.as_bytes())?;
        }
        writer.write_all(b"\"")?;
    }
    writer.write_all(b"\r\n")?;
    Ok(())
}

fn cell(value: &Value) -> Result<String, Error> {
    match value {
        Value::Null => Ok(String::new()),
        Value::String(s) => Ok(s.clone()),
        _ => Ok(serde_json::to_string(value)?),
    }
}

/// Keep structured context in JSON cells, avoiding a Cartesian expansion of
/// owners, branches or arrays which could invent unrelated associations.
pub(super) fn fields(
    writer: &mut impl Write,
    rows: &[Value],
    inventory: &[Value],
) -> Result<(), Error> {
    record(
        writer,
        &[
            "row_kind",
            "mapping_row_id",
            "ocsf_canonical",
            "ocsf_source_path",
            "ecspect_target",
            "target_type",
            "nickel_definitions_json",
            "group",
            "structural_status",
            "path_verified",
            "group_verified",
            "in_scope",
            "legacy_pin_status",
            "source_resolution_json",
            "target_context_json",
            "diagnostics_json",
            "semantic_equivalence",
            "source_attribute_json",
            "origin",
            "provenance_json",
            "delivery_in_scope",
            "exclusion_reason",
        ],
    )?;
    for row in rows {
        let status = if row["delivery_in_scope"] == false {
            "excluded"
        } else if row["path_verified"] == true
            && row["group_verified"] == true
            && row["in_scope"] == true
        {
            "paths_verified"
        } else {
            "review_required"
        };
        let values = [
            "id",
            "canonical",
            "source",
            "target",
            "target_type",
            "nickel_definitions",
            "group",
            "path_verified",
            "group_verified",
            "in_scope",
            "legacy_pin_status",
            "source_resolution",
            "target_context",
            "diagnostics",
        ]
        .iter()
        .map(|key| cell(&row[key]))
        .collect::<Result<Vec<_>, _>>()?;
        record(
            writer,
            &[
                "mapping",
                &values[0],
                &values[1],
                &values[2],
                &values[3],
                &values[4],
                &values[5],
                &values[6],
                status,
                &values[7],
                &values[8],
                &values[9],
                &values[10],
                &values[11],
                &values[12],
                &values[13],
                "not_certified",
                "",
                super::text(&row["origin"]),
                &cell(&row["provenance"])?,
                &cell(&row["delivery_in_scope"])?,
                &cell(&row["exclusion_reason"])?,
            ],
        )?;
    }
    for row in inventory
        .iter()
        .filter(|row| row["status"] == "unlinked" || row["status"] == "excluded")
    {
        record(
            writer,
            &[
                if row["status"] == "excluded" {
                    "source_excluded"
                } else {
                    "source_unlinked"
                },
                "",
                super::text(&row["canonical"]),
                "",
                "",
                "",
                "",
                "",
                super::text(&row["status"]),
                "",
                "",
                "",
                "",
                "",
                "",
                "",
                "not_certified",
                &serde_json::to_string(row)?,
                "",
                "",
                &cell(&row["delivery_in_scope"])?,
                &cell(&row["exclusion_reason"])?,
            ],
        )?;
    }
    Ok(())
}

/// Each group declaration is exported once. Its audit/pointer remains necessary
/// to consult ancestor conditions in the maintained Nickel audit document.
pub(super) fn groups(
    writer: &mut impl Write,
    index: &Value,
    audits: &Value,
    scope: &BTreeMap<String, bool>,
) -> Result<(), Error> {
    record(
        writer,
        &[
            "group",
            "audit",
            "pointer",
            "legacy_pin_status",
            "declaration_json",
            "ancestor_context",
            "delivery_in_scope",
            "scope_status",
        ],
    )?;
    for (id, group) in super::object(index)? {
        let audit = super::text(&group["audit"]);
        let pointer = super::text(&group["pointer"]);
        let declaration = audits
            .get(audit)
            .and_then(|a| a.pointer(pointer))
            .ok_or_else(|| super::invalid(format!("missing declaration {id}")))?;
        record(
            writer,
            &[
                id,
                audit,
                pointer,
                super::text(&group["pin_status"]),
                &serde_json::to_string(declaration)?,
                "consult full audit in correspondences/audits.ncl",
                match scope.get(id) {
                    Some(true) => "true",
                    Some(false) => "false",
                    None => "",
                },
                match scope.get(id) {
                    Some(true) => "retained",
                    Some(false) => "excluded",
                    None => "unreferenced",
                },
            ],
        )?;
    }
    Ok(())
}

/// Append native groups to the already written group header and historical rows.
pub(super) fn native_groups(
    writer: &mut impl Write,
    groups: &[Value],
    scope: &BTreeMap<String, bool>,
) -> Result<(), Error> {
    for group in groups {
        record(
            writer,
            &[
                super::text(&group["id"]),
                super::text(&group["path"]),
                "",
                "not_applicable_native",
                &serde_json::to_string(&group["declaration"])?,
                "standalone native Nickel declaration",
                match scope.get(super::text(&group["id"])) {
                    Some(true) => "true",
                    Some(false) => "false",
                    None => "",
                },
                match scope.get(super::text(&group["id"])) {
                    Some(true) => "retained",
                    Some(false) => "excluded",
                    None => "unreferenced",
                },
            ],
        )?;
    }
    Ok(())
}

pub(super) fn classes(writer: &mut impl Write, report: &Value) -> Result<(), Error> {
    let keys = [
        "source_class",
        "target_definition",
        "target",
        "status",
        "source_activities",
        "target_activities",
        "verified_declared_routes",
        "diagnostics",
        "conditions",
        "complete_equivalence",
        "delivery_in_scope",
        "exclusion_reason",
    ];
    record(writer, &keys)?;
    for row in super::array(&report["rows"])? {
        let values = keys
            .iter()
            .map(|key| cell(&row[key]))
            .collect::<Result<Vec<_>, _>>()?;
        record(
            writer,
            &values.iter().map(String::as_str).collect::<Vec<_>>(),
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quoted_cells_preserve_commas_quotes_newlines_and_unicode() -> Result<(), crate::Error> {
        let mut bytes = Vec::new();
        record(
            &mut bytes,
            &["source", "a,b", "\"quoted\"", "ligne\r\nsuivante é", ""],
        )?;
        assert_eq!(
            bytes,
            b"\"source\",\"a,b\",\"\"\"quoted\"\"\",\"ligne\r\nsuivante \xc3\xa9\",\"\"\r\n"
        );
        Ok(())
    }

    #[test]
    fn fields_keep_review_rows_and_unlinked_attributes_without_semantic_promotion()
    -> Result<(), crate::Error> {
        let rows = vec![json!({"id":0,"canonical":"classes.auth.attributes.user",
            "source":"class:auth.user","target":"user.name","target_type":"keyword",
            "group":"g","path_verified":true,"group_verified":false,"in_scope":true,
            "diagnostics":["another member failed"],"semantic_equivalence":"not_certified"})];
        let inventory = vec![
            json!({"canonical":"classes.auth.attributes.absent","status":"unlinked","type":"string_t"}),
            json!({"canonical":"classes.auth.attributes.user","status":"paths_verified"}),
        ];
        let mut bytes = Vec::new();
        fields(&mut bytes, &rows, &inventory)?;
        let text = String::from_utf8(bytes).map_err(|e| crate::Error::Invalid(e.to_string()))?;
        assert!(text.contains("\"review_required\""));
        assert!(text.contains("classes.auth.attributes.absent"));
        assert!(text.contains("another member failed"));
        assert!(!text.contains("\"paths_verified\""));
        assert_eq!(text.matches("\"not_certified\"").count(), 2);
        assert_eq!(text.lines().count(), 3);
        Ok(())
    }

    #[test]
    fn native_projection_exports_keep_identity_and_never_invent_legacy_proof()
    -> Result<(), crate::Error> {
        let rows = vec![
            json!({"id":3,"canonical":"classes.authentication.attributes.is_mfa",
            "source":"class:authentication.is_mfa","target":"event.ecspect.authentication.mfa_used",
            "origin":"native_nickel","legacy_pin_status":"not_applicable_native",
            "group":"native:authentication.flags","path_verified":true,"group_verified":true,"in_scope":true,
            "provenance":{"rule_sha256":"source-pin","operation":"identity_boolean"}}),
        ];
        let mut bytes = Vec::new();
        fields(&mut bytes, &rows, &[])?;
        let text = String::from_utf8(bytes).map_err(|e| crate::Error::Invalid(e.to_string()))?;
        assert!(text.contains("native_nickel"));
        assert!(text.contains("source-pin"));
        assert!(text.contains("not_applicable_native"));
        assert!(text.contains("not_certified"));
        let native = vec![
            json!({"id":"native:authentication.flags","path":"correspondences/native/flags.ncl",
            "declaration":{"format_version":1,"id":"authentication.flags"}}),
        ];
        let mut bytes = Vec::new();
        groups(&mut bytes, &json!({}), &json!({}), &BTreeMap::new())?;
        native_groups(&mut bytes, &native, &BTreeMap::new())?;
        let text = String::from_utf8(bytes).map_err(|e| crate::Error::Invalid(e.to_string()))?;
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("not_applicable_native"));
        assert!(text.contains("standalone native Nickel declaration"));
        assert!(!text.contains("verified_paths"));
        Ok(())
    }

    #[test]
    fn output_errors_are_propagated() {
        struct Fails;
        impl std::io::Write for Fails {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("disk full"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        assert!(record(&mut Fails, &["cell"]).is_err());
    }
}

//! Derive scoped correspondence rows from the Finding analysis declaration.
use super::{Error, invalid};
use serde_json::{Value, json};

const SOURCE: &str = "anomaly_analyses";
const TARGET: &str = "event.ecspect.anomaly_analysis";

pub(crate) struct Branch {
    pub(crate) field: String,
    pub(crate) target: String,
    pub(crate) source_object: Option<&'static str>,
    pub(crate) predicate: Value,
}

pub(crate) fn branches(declaration: &Value) -> Result<Vec<Branch>, Error> {
    let mut rows = Vec::new();
    push(&mut rows, SOURCE, TARGET, None, "ordered_objects");
    let source = format!("{SOURCE}[].analysis_targets");
    let target = format!("{TARGET}.analysis_targets");
    push(
        &mut rows,
        &source,
        &target,
        Some("anomaly_analysis"),
        "ordered_objects",
    );
    for (field, slot) in [("name", "reported_name"), ("type", "category_label")] {
        push(
            &mut rows,
            &format!("{source}[].{field}"),
            &format!("{target}.{slot}"),
            Some("analysis_target"),
            "reported_text_without_inferred_role",
        );
    }
    for (role, object) in [("anomalies", "anomaly"), ("baselines", "baseline")] {
        let pattern = &declaration["patterns"]["patterns"][role];
        let source_root = format!("{SOURCE}[].{role}");
        let target_root = format!("{TARGET}.{role}");
        push(
            &mut rows,
            &source_root,
            &target_root,
            Some("anomaly_analysis"),
            "ordered_objects",
        );
        for (field, slot) in fields(&pattern["text"])? {
            push(
                &mut rows,
                &format!("{source_root}[].{field}"),
                &format!("{target_root}.{}", text(slot)?),
                Some(object),
                "reported_text",
            );
        }
        let source = format!("{source_root}[].observations");
        let target = format!("{target_root}.observations");
        push(&mut rows, &source, &target, Some(object), "ordered_objects");
        let observation = &pattern["observations"];
        push(
            &mut rows,
            &format!("{source}[].value"),
            &format!("{target}.{}", text(&observation["value"])?),
            Some("observation"),
            "reported_text",
        );
        for (branch, encoding) in [
            ("signed_long", "nonnegative_signed_long"),
            ("exact_decimal", "exact_decimal_outside_signed_long"),
        ] {
            push(
                &mut rows,
                &format!("{source}[].count"),
                &format!("{target}.{}", text(&observation["count"][branch])?),
                Some("observation"),
                encoding,
            );
        }
        span(
            &mut rows,
            &format!("{source}[].timespan"),
            &format!("{target}.timespan"),
            &declaration["timespan"],
        )?;
    }
    Ok(rows)
}

fn span(rows: &mut Vec<Branch>, source: &str, target: &str, rule: &Value) -> Result<(), Error> {
    push(
        rows,
        source,
        target,
        Some("observation"),
        "reported_timespan",
    );
    for (field, branches) in fields(&rule["durations"])? {
        for (branch, encoding) in [
            ("signed_long", "signed_long_in_source_units"),
            (
                "exact_decimal",
                "exact_decimal_in_source_units_outside_signed_long",
            ),
        ] {
            if let Some(slot) = branches.get(branch) {
                push(
                    rows,
                    &format!("{source}.{field}"),
                    &format!("{target}.{}", text(slot)?),
                    Some("timespan"),
                    encoding,
                );
            }
        }
    }
    for (field, slot) in fields(&rule["interval"])? {
        let encoding = if field.ends_with("_dt") {
            "reported_datetime_spelling"
        } else {
            "exact_epoch_millis"
        };
        let row = push(
            rows,
            &format!("{source}.{field}"),
            &format!("{target}.{}", text(slot)?),
            Some("timespan"),
            encoding,
        );
        row.predicate["paired_date"] = json!("both_present_require_exact_same_instant");
    }
    push(
        rows,
        &format!("{source}.type"),
        &format!("{target}.{}", text(&rule["type_label"])?),
        Some("timespan"),
        "reported_text",
    );
    for (branch, encoding) in [
        ("known", "pinned_type_code"),
        ("unresolved", "reserved_type_code"),
    ] {
        let code = &rule["type_id"][branch];
        let row = push(
            rows,
            &format!("{source}.type_id"),
            &format!("{target}.{}", text(&code["target"])?),
            Some("timespan"),
            encoding,
        );
        row.predicate["values"] = code["values"].clone();
    }
    Ok(())
}

fn push<'a>(
    rows: &'a mut Vec<Branch>,
    field: &str,
    target: &str,
    source_object: Option<&'static str>,
    encoding: &str,
) -> &'a mut Branch {
    let mut predicate = json!({"encoding":encoding,
        "occurrence":"same_source_analysis_pattern_and_observation",
        "source_order":"preserved","duplicates":"preserved","explicit_empty":"preserved"});
    if matches!(encoding, "ordered_objects" | "reported_timespan") {
        predicate["scalar_object_owner_path"] = json!(target);
    }
    let index = rows.len();
    rows.push(Branch {
        field: field.into(),
        target: target.into(),
        source_object,
        predicate,
    });
    &mut rows[index]
}

fn text(value: &Value) -> Result<&str, Error> {
    value
        .as_str()
        .ok_or_else(|| invalid("Missing Finding analysis correspondence target"))
}

fn fields(value: &Value) -> Result<impl Iterator<Item = (&String, &Value)>, Error> {
    value
        .as_object()
        .map(|record| record.iter())
        .ok_or_else(|| invalid("Missing Finding analysis correspondence fields"))
}

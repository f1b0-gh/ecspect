//! Header text belongs to a verified message, independently of sender presence.
#![forbid(unsafe_code)]
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

const FIELDS: [&str; 5] = [
    "from_mailbox",
    "sender_mailbox",
    "raw_header",
    "smtp_from",
    "return_path",
];

fn project_fields(
    fields: &[&str],
    plan: &ConversionPlan,
    source: &Value,
    context: &Value,
) -> Result<Option<Value>, Error> {
    let raw = serde_json::to_vec(source)?;
    let supplied = serde_json::to_vec(context)?;
    let hash = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let declarations = fields
        .iter()
        .map(|field| {
            (
                format!("email_{field}"),
                AssociationDeclaration {
                    source_sha256: hash(&raw),
                    context_sha256: hash(&supplied),
                    pairs: vec![OccurrencePair {
                        source: "/email".into(),
                        target: "/ecspect/target/email_source".into(),
                    }],
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    let result = plan.project_with_associations(&raw, &supplied, &declarations)?;
    assert_eq!(result.original, raw);
    assert_eq!(result.context, supplied);
    assert!(!result.report.complete_source_conversion);
    if result.candidate.is_none() {
        eprintln!("refusal={:?}", result.report.refusal);
    }
    result
        .candidate
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(Error::from)
}

fn project(plan: &ConversionPlan, source: &Value, context: &Value) -> Result<Option<Value>, Error> {
    project_fields(&FIELDS, plan, source, context)
}

fn context(activity: u64) -> Value {
    let mut v = json!({"@timestamp":"2026-11-26T00:00:00Z", "message":"Unchanged vendor log",
        "event":{"kind":"event","dataset":"qualification.email_headers","action":"vendor.mail",
            "sequence":9007199254740993_i64,
            "ecspect":{"source_schema":{"classification":{"schema_class":"email_activity"}}}},
        "email":{"subject":"Unchanged subject","message_id":"message-1","from":{"address":["alice@example.test"]}},
        "ecspect":{"target":{"email_source":{"source_class":"message",
            "message_uid_ref":"/email/message_id","from_ref":"/email/from/address/0","direction_unmapped_code":0}}}});
    if (1..=5).contains(&activity) {
        v["event"]["category"] = json!(["email"]);
        v["ecspect"]["class"] = json!("email");
        v["ecspect"]["activity"] = json!(match activity {
            1 => "send",
            2 => "receive",
            3 => "scan",
            4 => "trace",
            _ => "relay",
        });
    } else {
        v["ecspect"]["normalization"] = json!({"unmapped":[{"source_field":"activity_id","reason":"unknown_value","source_value":activity.to_string()}]});
    }
    v
}

#[test]
fn email_headers_require_message_identity_separate_from_source_presence() -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ConversionPlan::load(&Catalogue::load(&root)?, "ocsf.email_activity.header_text")?;
    for activity in [1, 0, 99, 2, 3, 4, 5] {
        let ctx = context(activity);
        let mut source = json!({"class_uid":4009,"activity_id":activity,"email":{
            "from":"alice@example.test","message_uid":"message-1",
            "from_mailbox":"Alice <alice@example.test>","sender_mailbox":"Gateway <gateway@example.test>",
            "raw_header":"From: Alice <alice@example.test>\r\nSubject: É 🦀\r\n\tfolded line\r\n",
            "smtp_from":"bounce@example.test","return_path":"BOUNCE@example.test"}});
        let mut expected = ctx.clone();
        for field in FIELDS {
            expected["ecspect"]["target"]["email_source"][field] = source["email"][field].clone();
        }
        let candidate = project(&plan, &source, &ctx)?
            .ok_or_else(|| Error::Invalid(format!("email headers refused for {activity}")))?;
        assert_eq!(candidate, expected);
        assert_eq!(
            project(&plan, &source, &candidate)?,
            Some(candidate.clone())
        );
        let mut bad = ctx.clone();
        bad["email"]["message_id"] = json!("other-message");
        assert!(project(&plan, &source, &bad)?.is_none());
        let mut bad = source.clone();
        bad["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("email fixture".into()))?
            .remove("from");
        assert!(
            project(&plan, &bad, &ctx)?.is_none(),
            "Message-ID alone must not satisfy sender/recipient presence"
        );
        bad["email"]["to"] = json!(["recipient@example.test"]);
        assert_eq!(project(&plan, &bad, &ctx)?, Some(expected.clone()));
        for invalid_to in [
            Value::Null,
            json!("recipient@example.test"),
            json!([null]),
            json!([42]),
            json!([{}]),
        ] {
            let mut bad = source.clone();
            bad["email"]["to"] = invalid_to;
            assert!(
                project(&plan, &bad, &ctx)?.is_none(),
                "all supplied presence members must have the declared shape"
            );
        }
        let mut missing_identity = source.clone();
        missing_identity["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("email fixture".into()))?
            .remove("message_uid");
        assert!(project(&plan, &missing_identity, &ctx)?.is_none());
        for identity in [
            Value::Null,
            json!(""),
            json!(" "),
            json!(false),
            json!("other-message"),
        ] {
            let mut bad = source.clone();
            bad["email"]["message_uid"] = identity;
            assert!(project(&plan, &bad, &ctx)?.is_none());
        }
        for field in FIELDS {
            let mut bad = source.clone();
            bad["email"][field] = Value::Null;
            assert!(project(&plan, &bad, &ctx)?.is_none());
            let mut bad = expected.clone();
            bad["ecspect"]["target"]["email_source"][field] = json!("conflicting value");
            assert!(project(&plan, &source, &bad)?.is_none());
        }
        for field in ["smtp_from", "return_path"] {
            let mut bad = source.clone();
            bad["email"][field] = json!("not an email address");
            assert!(project(&plan, &bad, &ctx)?.is_none());
        }
        source["email"]["raw_header"] = json!("\r\nÉ 🦀 ".repeat(8_000));
        expected["ecspect"]["target"]["email_source"]["raw_header"] =
            source["email"]["raw_header"].clone();
        assert_eq!(project(&plan, &source, &ctx)?, Some(expected));
        eprintln!("email_header_text: activity={activity} accepted=3 replayed=1 refused=25");
    }
    Ok(())
}

#[test]
fn email_mailbox_arrays_preserve_order_duplicates_and_message_identity() -> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let plan = ConversionPlan::load(
        &Catalogue::load(&root)?,
        "ocsf.email_activity.mailbox_text_arrays",
    )?;
    let fields = [
        "to_mailboxes",
        "cc_mailboxes",
        "bcc_mailboxes",
        "reply_to_mailboxes",
    ];
    for activity in [1, 0, 99, 2, 3, 4, 5] {
        let ctx = context(activity);
        let mut source = json!({"class_uid":4009,"activity_id":activity,"email":{
            "from":"alice@example.test","message_uid":"message-1"}});
        let mut expected = ctx.clone();
        for field in fields {
            let names = json!([
                format!("Zoe {field} <z@example.test>"),
                "É 🦀 <a@example.test>",
                format!("Zoe {field} <z@example.test>"),
                ""
            ]);
            source["email"][field] = names.clone();
            expected["ecspect"]["target"]["email_source"][field] = names;
        }
        let project =
            |input: &Value, supplied: &Value| project_fields(&fields, &plan, input, supplied);
        let candidate = project(&source, &ctx)?
            .ok_or_else(|| Error::Invalid("mailbox arrays refused".into()))?;
        assert_eq!(candidate, expected);
        assert_eq!(project(&source, &candidate)?, Some(expected.clone()));
        let mut empty = source.clone();
        let mut empty_expected = ctx.clone();
        for field in fields {
            empty["email"][field] = json!([]);
            empty_expected["ecspect"]["target"]["email_source"][field] = json!([]);
        }
        assert_eq!(project(&empty, &ctx)?, Some(empty_expected));
        let mut absent = source.clone();
        for field in fields {
            absent["email"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("email object".into()))?
                .remove(field);
        }
        assert_eq!(project(&absent, &ctx)?, Some(ctx.clone()));
        assert!(project(&absent, &expected)?.is_none());
        for field in fields {
            for value in [
                Value::Null,
                json!("one scalar"),
                json!(false),
                json!(7),
                json!({}),
                json!([null]),
                json!(["valid", 42]),
                json!(["valid", false]),
                json!([[]]),
            ] {
                let mut bad = source.clone();
                bad["email"][field] = value;
                assert!(project(&bad, &ctx)?.is_none(), "invalid array for {field}");
            }
            for value in [
                json!([
                    source["email"][field][3],
                    source["email"][field][0],
                    source["email"][field][1],
                    source["email"][field][2]
                ]),
                json!([
                    source["email"][field][0],
                    source["email"][field][1],
                    source["email"][field][3]
                ]),
                json!("scalar"),
                Value::Null,
            ] {
                let mut bad = expected.clone();
                bad["ecspect"]["target"]["email_source"][field] = value;
                assert!(
                    project(&source, &bad)?.is_none(),
                    "existing array conflict for {field}"
                );
            }
        }
        for identity in [json!("other-message"), json!(""), json!(" "), Value::Null] {
            let mut bad = source.clone();
            bad["email"]["message_uid"] = identity;
            assert!(project(&bad, &ctx)?.is_none());
        }
        let mut missing_presence = source.clone();
        missing_presence["email"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("email object".into()))?
            .remove("from");
        assert!(project(&missing_presence, &ctx)?.is_none());
        let mut wrong_message = ctx.clone();
        wrong_message["email"]["message_id"] = json!("other-message");
        assert!(project(&source, &wrong_message)?.is_none());
        eprintln!("email_mailbox_arrays: activity={activity} accepted=3 replayed=1 refused=59");
    }
    Ok(())
}

#[test]
fn email_mailbox_array_declarations_require_local_identity_and_matching_cardinality()
-> Result<(), Error> {
    let root = std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.email_activity.mailbox_text_arrays")?;
    let spec = json!({"format_version":1,"id":plan.identity().id,
        "source":plan.identity().source,"routes":plan.routes(),"rules":plan.rules()});
    let compile = |spec: &Value| {
        let nickel = format!(
            "std.deserialize 'Json {}",
            serde_json::to_string(&serde_json::to_string(spec)?)?
        );
        ConversionPlan::compile(&catalogue, nickel.as_bytes())
    };
    compile(&spec)?;
    for (pointer, value) in [
        ("/rules/0/target_encoding", json!("scalar")),
        ("/rules/0/target_encoding", json!("singleton_array")),
        ("/rules/0/source_encoding", json!({"kind":"text"})),
        (
            "/rules/0/source_encoding",
            json!({"kind":"json_value","max_bytes":1024}),
        ),
        ("/rules/0/source_value_field", json!("from_mailbox")),
        (
            "/rules/0/reference_route/source_identity",
            json!("selected_object"),
        ),
        (
            "/rules/0/reference_route/source_identity",
            json!("parent_presence"),
        ),
        ("/rules/0/reference_route/identity", json!([])),
        ("/rules/0/reference_route", Value::Null),
        (
            "/rules/0/target_path",
            json!("ecspect.target.email_source.from_mailbox"),
        ),
    ] {
        let mut bad = spec.clone();
        *bad.pointer_mut(pointer)
            .ok_or_else(|| Error::Invalid(format!("missing declaration test path {pointer}")))? =
            value;
        assert!(
            compile(&bad).is_err(),
            "accepted declaration change at {pointer}"
        );
    }
    let mut override_spec = spec.clone();
    override_spec["rules"][0]["reference_route"]["forbidden_source_fields"] = json!(["uid"]);
    assert!(compile(&override_spec).is_err());
    let mut scalar = spec.clone();
    scalar["rules"][0]["source_encoding"] = json!({"kind":"text"});
    scalar["rules"][0]["source_value_field"] = json!("from_mailbox");
    assert!(
        compile(&scalar).is_err(),
        "scalar source cannot use array-preserving target encoding"
    );
    let mut nonlocal = spec;
    nonlocal["rules"][0]["reference_route"]["links"] =
        nonlocal["rules"][0]["reference_route"]["identity"][0]["links"].clone();
    assert!(
        compile(&nonlocal).is_err(),
        "text array cannot traverse a reference chain"
    );
    Ok(())
}

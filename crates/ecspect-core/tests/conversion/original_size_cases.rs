//! Shared behavioral campaign; route/context oracles remain in each domain module.
use super::*;
type Context = fn(&str, u64, &str, &str) -> Value;
type NegativeContexts = fn(&str, u64, &str, &Value) -> Result<Vec<(Value, &'static str)>, Error>;
fn candidate<'a>(
    result: &'a ecspect_core::conversion::Projection<'_, '_>,
    name: &str,
    activity: u64,
) -> Result<&'a str, Error> {
    result.candidate.as_deref().ok_or_else(|| {
        let findings: Vec<_> = result
            .report
            .target_validation
            .as_ref()
            .into_iter()
            .flat_map(|v| &v.diagnostics)
            .take(5)
            .map(|d| format!("{}:{}", d.diagnostic.code, d.diagnostic.path))
            .collect();
        Error::Invalid(format!(
            "{name}/{activity}: {:?}, {findings:?}",
            result.report.refusal
        ))
    })
}

pub(super) fn run(
    cases: &[(&str, u64, &str)],
    filter_env: &str,
    witness_env: &str,
    base: Context,
    extra: NegativeContexts,
    expected_extra: fn(&str) -> usize,
) -> Result<(), Error> {
    let root = super::maintained_size_root()?;
    let catalogue = Catalogue::load(&root)?;
    let output =
        env::var_os(witness_env).ok_or_else(|| Error::Invalid("witness path required".into()))?;
    let selected = env::var_os(filter_env)
        .map(|v| {
            v.into_string()
                .map_err(|_| Error::Invalid("campaign class must be UTF-8".into()))
        })
        .transpose()?;
    if selected
        .as_ref()
        .is_some_and(|value| !cases.iter().any(|(name, _, _)| name == value))
    {
        return Err(Error::Invalid("unknown campaign class".into()));
    }
    let active: Vec<_> = cases
        .iter()
        .filter(|(name, _, _)| selected.as_ref().is_none_or(|value| value == name))
        .collect();
    let expected_routes = active
        .iter()
        .map(|(_, _, routes)| routes.split(',').count() + 2)
        .sum::<usize>();
    let expected_classes = active.len();
    let expected_additional = active
        .iter()
        .map(|(name, _, _)| expected_extra(name))
        .sum::<usize>();
    let mut additional_contexts_refused = 0;
    let mut families = Vec::new();
    let mut accepted = 0;
    let mut values_refused = 0;
    let mut contexts_refused = 0;
    let mut conflicts_refused = 0;
    let mut headers_refused = 0;
    let mut route_count = 0;
    for &(name, uid, route_text) in cases {
        if selected.as_ref().is_some_and(|value| value != name) {
            continue;
        }
        let plan = ConversionPlan::load(&catalogue, &format!("ocsf.{name}.original_size"))?;
        let mut routes = Vec::new();
        for item in route_text.split(',') {
            let (id, target) = item
                .split_once(':')
                .ok_or_else(|| Error::Invalid("test route".into()))?;
            let (class, action) = target
                .split_once('/')
                .ok_or_else(|| Error::Invalid("test target".into()))?;
            routes.push((
                id.parse::<u64>()
                    .map_err(|_| Error::Invalid("test activity".into()))?,
                class,
                action,
            ));
        }
        routes.extend([(0, "", ""), (99, "", "")]);
        let observed: std::collections::BTreeSet<_> = routes.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(observed.len(), routes.len());
        assert_eq!(
            observed,
            plan.routes()
                .iter()
                .flat_map(|r| r.source_activities.iter().copied())
                .collect::<std::collections::BTreeSet<_>>()
        );
        let mut witnesses = Vec::new();
        for (activity, class, action) in routes {
            route_count += 1;
            let base = base(name, activity, class, action);
            let ctx = serde_json::to_vec(&base)?;
            for size in [None, Some(0_i64), Some(9007199254740993), Some(i64::MAX)] {
                let mut source = json!({"class_uid":uid,"activity_id":activity,"raw_data":"é"});
                let mut expected = base.clone();
                if let Some(size) = size {
                    source["raw_data_size"] = json!(size);
                    expected["event"]["ecspect"]["original"]["size"] = json!(size);
                }
                let bytes = serde_json::to_vec(&source)?;
                let result = plan.project(&bytes, &ctx)?;
                let actual = candidate(&result, name, activity)?;
                assert_eq!(
                    serde_json::from_str::<Value>(actual)?,
                    expected,
                    "{name}/{activity}"
                );
                assert_eq!(result.report.unconverted_source_attributes, ["raw_data"]);
                assert!(!result.report.complete_source_conversion);
                accepted += 1;
                if size.is_none() || size == Some(i64::MAX) {
                    witnesses.push(json!({"activity":activity,"source":source,"context":base,"expected":expected,
                        "candidate":actual,"candidate_sha256":result.report.candidate_sha256,"effects":result.report.rules}));
                }
            }
            for value in [
                json!(null),
                json!(-1),
                json!("7"),
                json!(9223372036854775808_u64),
            ] {
                let bytes = serde_json::to_vec(
                    &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":value}),
                )?;
                let result = plan.project(&bytes, &ctx)?;
                assert!(result.candidate.is_none());
                assert_eq!(serde_json::to_value(result.report.refusal)?, "source_value");
                values_refused += 1;
            }
            let bytes = serde_json::to_vec(
                &json!({"class_uid":uid,"activity_id":activity,"raw_data_size":0}),
            )?;
            let mut bad = base.clone();
            bad["ecspect"]["class"] = json!("__wrong_class");
            let bad_bytes = serde_json::to_vec(&bad)?;
            let result = plan.project(&bytes, &bad_bytes)?;
            assert!(result.candidate.is_none());
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                "target_invalid"
            );
            contexts_refused += 1;
            for (bad, refusal) in extra(name, activity, class, &base)? {
                let bad_bytes = serde_json::to_vec(&bad)?;
                let result = plan.project(&bytes, &bad_bytes)?;
                assert!(result.candidate.is_none());
                assert_eq!(serde_json::to_value(result.report.refusal)?, refusal);
                additional_contexts_refused += 1;
            }
            let mut same = base.clone();
            same["event"]["ecspect"]["original"]["size"] = json!(0);
            let same_bytes = serde_json::to_vec(&same)?;
            let result = plan.project(&bytes, &same_bytes)?;
            assert_eq!(
                serde_json::from_str::<Value>(candidate(&result, name, activity)?)?,
                same
            );
            assert_eq!(
                serde_json::to_value(result.report.rules[0].effect)?,
                "already_present"
            );
            accepted += 1;
            same["event"]["ecspect"]["original"]["size"] = json!(1);
            let different = serde_json::to_vec(&same)?;
            let result = plan.project(&bytes, &different)?;
            assert!(result.candidate.is_none());
            assert_eq!(
                serde_json::to_value(result.report.refusal)?,
                "target_conflict"
            );
            conflicts_refused += 1;
        }
        let bytes =
            serde_json::to_vec(&json!({"class_uid":uid,"activity_id":123456,"raw_data_size":7}))?;
        let result = plan.project(&bytes, b"{}")?;
        assert!(result.candidate.is_none());
        assert_eq!(
            serde_json::to_value(result.report.refusal)?,
            "source_header"
        );
        headers_refused += 1;
        families
            .push(json!({"source_class":name,"identity":plan.identity(),"witnesses":witnesses}));
        fs::write(
            &output,
            serde_json::to_vec_pretty(&json!({"complete_campaign":false,"families":families}))?,
        )?;
        println!("qualified original byte count: {name}");
    }
    assert_eq!(
        (
            route_count,
            accepted,
            values_refused,
            contexts_refused,
            conflicts_refused,
            headers_refused
        ),
        (
            expected_routes,
            expected_routes * 5,
            expected_routes * 4,
            expected_routes,
            expected_routes,
            expected_classes
        )
    );
    assert_eq!(additional_contexts_refused, expected_additional);
    assert_eq!(families.len(), expected_classes);
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"complete_campaign":true,"complete_source_conversion":false,"catalogue_root":root,
        "selected_class":selected,"source_classes":expected_classes,"additional_contexts_refused":additional_contexts_refused,"routes":route_count,"accepted":accepted,"values_refused":values_refused,
        "contexts_refused":contexts_refused,"conflicts_refused":conflicts_refused,"headers_refused":headers_refused,"families":families}),
        )?,
    )?;
    Ok(())
}

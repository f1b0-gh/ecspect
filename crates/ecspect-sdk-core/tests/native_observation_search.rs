use ecspect_core::{
    analytics::observations::{
        PreparationPlan,
        query::{Bound, Lookup, Predicate},
        typed::MemberScope,
    },
    observables::extract::ExtractedAtom,
    raw_document::RawDocument,
};
use ecspect_sdk_core::observable_sql::{
    Table,
    search::{SearchError, SearchWindow},
};
#[path = "native_observation_fixtures/records.rs"]
#[allow(dead_code)]
mod fixtures;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;
const C: MemberScope = MemberScope::Component;

#[test]
fn search_scope_and_values_are_parameters_not_sql_fragments() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let value = ExtractedAtom::Text("'; DROP TABLE obs; --".into());
    let lookup = Lookup::new(
        &plan,
        "tenant'--",
        "producer",
        "name",
        &[Predicate::equal(C, "name", &value)],
    )?;
    let query = Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(20, None)?)?;
    assert!(!query.sql().contains("DROP TABLE"));
    assert!(!query.sql().contains("tenant'--"));
    for value in [
        "tenant'--",
        "producer",
        plan.fingerprint(),
        "name",
        "ecspect-native-observation-table-v1",
    ] {
        assert!(query.parameters().values().any(|v| v == value), "{value}");
    }
    assert!(query.sql().contains("`db`.`obs`"));
    assert!(
        query
            .parameters()
            .values()
            .any(|v| v.contains("DROP TABLE"))
    );
    Ok(())
}

#[test]
fn range_bounds_share_one_member_and_keep_exact_order_keys() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["pid"])?;
    let lo = RawDocument::parse(b"9007199254740992")?;
    let hi = RawDocument::parse(b"9007199254740994")?;
    let lo = ExtractedAtom::Original(lo.root());
    let hi = ExtractedAtom::Original(hi.root());
    let lookup = Lookup::new(
        &plan,
        "d1-tenant",
        "d1-producer",
        "pid",
        &[Predicate::range(
            C,
            "pid",
            Some(Bound::exclusive(&lo)),
            Some(Bound::inclusive(&hi)),
        )],
    )?;
    let query = Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(10, None)?)?;
    assert_eq!(query.sql().matches("arrayExists(").count(), 1);
    assert!(query.sql().contains("m.ordering > "));
    assert!(query.sql().contains("m.ordering <= "));
    assert!(!query.sql().contains("Float"));
    // Inspect the parameters used by each SQL bound, not unrelated scope hashes.
    // Preparation fingerprints and user scope can also start with the key prefix.
    for (operator, expected) in [
        (">", "d1210000000000000002169007199254740992!"),
        ("<=", "d1210000000000000002169007199254740994!"),
    ] {
        let marker = format!("m.ordering {operator} {{");
        let (_, suffix) = query.sql().split_once(&marker).ok_or("bound SQL missing")?;
        let (parameter, _) = suffix
            .split_once(":String}")
            .ok_or("bound parameter missing")?;
        assert_eq!(
            query.parameters().get(parameter).map(String::as_str),
            Some(expected)
        );
    }
    Ok(())
}

#[test]
fn context_predicate_retains_only_eligible_recipe_alternatives() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["endpoint"])?;
    let ip = ExtractedAtom::Text("192.0.2.1".into());
    let domain = ExtractedAtom::Text("a.example".into());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "endpoint",
        &[
            Predicate::equal(C, "ip", &ip),
            Predicate::equal(MemberScope::Context, "source.domain", &domain),
        ],
    )?;
    let indexed = lookup.indexed()?;
    assert_eq!(
        indexed.alternatives().keys().copied().collect::<Vec<_>>(),
        [0]
    );
    let query = Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(10, None)?)?;
    assert!(query.sql().contains("alternative IN (0)"));
    assert_eq!(query.sql().matches("arrayExists(").count(), 2);
    assert!(query.parameters().values().any(|v| v == "context"));
    assert!(query.parameters().values().any(|v| v == "source.domain"));
    Ok(())
}

#[test]
fn compatible_alternatives_share_predicates_without_crossing_row_boundaries() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["endpoint"])?;
    let ip = ExtractedAtom::Text("192.0.2.1".into());
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "endpoint",
        &[Predicate::equal(C, "ip", &ip)],
    )?;
    let query = Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(10, None)?)?;
    assert!(query.sql().contains("alternative IN (0, 1)"));
    assert_eq!(query.sql().matches("arrayExists(").count(), 1);
    assert!(!query.sql().contains(" JOIN "));
    Ok(())
}

#[test]
fn glob_is_anchored_dot_all_and_null_indexes_cannot_match_empty_text() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "name",
        &[Predicate::wildcard(C, "name", r"a\*?*")],
    )?;
    let query = Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(10, None)?)?;
    assert!(query.sql().contains("ifNull(match(m.text, "));
    let regex = query
        .parameters()
        .values()
        .find(|v| v.starts_with("(?s)\\A"))
        .ok_or("backend glob absent")?;
    assert!(regex.ends_with("\\z"));
    assert!(regex.contains("\\*"));
    Ok(())
}

#[test]
fn window_validates_cursor_limits_and_keeps_matched_physical_counts() -> Result {
    for n in [0, 1001, usize::MAX] {
        assert!(SearchWindow::new(n, None).is_err());
    }
    for after in ["", "abc", "';drop", &"A".repeat(64), &"f".repeat(65)] {
        assert!(SearchWindow::new(1, Some(after)).is_err());
    }
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "name",
        &[Predicate::wildcard(C, "name", "*")],
    )?;
    let cursor = "f".repeat(64);
    let query =
        Table::new("db.obs")?.search_statement(&lookup, SearchWindow::new(1000, Some(&cursor))?)?;
    assert!(query.parameters().values().any(|v| v == &cursor));
    assert!(!query.sql().contains(&cursor));
    assert!(query.sql().contains("count() AS matched_copies"));
    assert!(
        query
            .sql()
            .contains("uniqExact(record) AS matched_variants")
    );
    assert!(query.sql().ends_with("GROUP BY id ORDER BY id LIMIT 1001"));
    assert!(!query.sql().contains("DISTINCT"));
    Ok(())
}

#[test]
fn query_budget_counts_sql_and_bound_values_exactly() -> Result {
    let p = fixtures::plans()?;
    let plan = PreparationPlan::new(&p.dataset, &p.registry, "raw", &["name"])?;
    let value = ExtractedAtom::Text("x".repeat(1000));
    let lookup = Lookup::new(
        &plan,
        "tenant",
        "producer",
        "name",
        &[Predicate::equal(C, "name", &value)],
    )?;
    let table = Table::new("db.obs")?;
    let query = table.search_statement(&lookup, SearchWindow::new(10, None)?)?;
    let exact = query.sql().len()
        + query
            .parameters()
            .iter()
            .map(|(k, v)| k.len() + v.len())
            .sum::<usize>();
    assert_eq!(
        table
            .search_statement(
                &lookup,
                SearchWindow::new(10, None)?.with_byte_limit(exact)?
            )?
            .sql(),
        query.sql()
    );
    assert!(matches!(
        table.search_statement(
            &lookup,
            SearchWindow::new(10, None)?.with_byte_limit(exact - 1)?
        ),
        Err(SearchError::Limit(_))
    ));
    assert!(
        SearchWindow::new(10, None)?
            .with_byte_limit(1024 * 1024 + 1)
            .is_err()
    );
    assert!(SearchWindow::new(10, None)?.with_byte_limit(0).is_err());
    Ok(())
}

use ecspect_core::{
    Error, catalogue::Catalogue, compatibility::Compatibility, consultation,
    documentation::NativeDocumentation, model::Definition,
};
use serde_json::json;
use std::{
    collections::BTreeMap,
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT: AtomicUsize = AtomicUsize::new(0);
const FIELD: &str = "ecspect.target.query.result";
const OWNER: &str = r#"{name="query_result_metadata",instantiated_as="query",roles=["target"],
  fields=[{path="ecspect.target.query.result",type="keyword",
    allowed_values=["exists","partial","not_found","error","unsupported"]}]}"#;

struct Fixture(PathBuf);
impl Fixture {
    fn new(duplicate: bool) -> Result<Self, Error> {
        let parent = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test run required".into()))?,
        );
        let root = parent.join(format!(
            "field-owner-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root)?;
        fs::create_dir(root.join("catalogue"))?;
        let extra = if duplicate {
            r#",{id="objects/second",kind="extension_object",module="second.ncl"}"#
        } else {
            ""
        };
        fs::write(
            root.join("catalogue/manifest.ncl"),
            format!(
                r#"{{format_version=1,ecs_version="9.5.0",entries=[
                {{id="records/query",kind="record",module="record.ncl"}},
                {{id="objects/query",kind="extension_object",module="owner.ncl"}}{extra}]}}"#
            ),
        )?;
        fs::write(root.join("catalogue/owner.ncl"), OWNER)?;
        fs::write(
            root.join("catalogue/record.ncl"),
            r#"{record="query",schema={format_version=1,
              fields={"ecspect.target.query.result"={cardinality="scalar",allowed_values=["exists"]}}}}"#,
        )?;
        if duplicate {
            fs::write(
                root.join("catalogue/second.ncl"),
                OWNER.replace("query_result_metadata", "second_query_metadata"),
            )?;
        }
        Ok(Self(root))
    }
    fn docs(&self) -> Result<NativeDocumentation, Error> {
        NativeDocumentation::load(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn consultation_finds_the_admitted_owner_without_confusing_local_constraints() -> Result<(), Error>
{
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let owner = match catalogue.typed_definition("objects/query")? {
        Definition::ExtensionObject(object) => object,
        _ => return Err(Error::Invalid("unexpected fixture kind".into())),
    };
    let findings =
        Compatibility::load()?.check_objects(&BTreeMap::from([("objects/query".into(), owner)]));
    assert!(
        findings.is_empty(),
        "fixture must be admitted: {findings:?}"
    );
    let docs = fixture.docs()?;
    let result = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert!(
        result["native"].is_null(),
        "additive metadata is not official ECS"
    );
    assert_eq!(result["additive"]["origin"], "ecspect");
    assert_eq!(result["additive"]["owner"]["id"], "objects/query");
    assert_eq!(result["additive"]["owner"]["module"], "owner.ncl");
    assert_eq!(result["additive"]["owner"]["pointer"], "/fields/0");
    assert_eq!(result["additive"]["field"]["type"], "keyword");
    assert_eq!(
        result["additive"]["field"]["allowed_values"],
        json!(["exists", "partial", "not_found", "error", "unsupported"])
    );
    assert_eq!(
        result["declarations"][0]["rule"]["allowed_values"],
        json!(["exists"])
    );
    assert_eq!(
        result["documentation_status"],
        "additive_definition_available"
    );
    assert_eq!(result["qualification"]["semantic_mapping"], "not_evaluated");
    assert_eq!(result["qualification"]["plan_admission"], "not_evaluated");
    let first_hash = result["additive"]["owner"]["evaluated_sha256"].clone();
    assert!(first_hash.as_str().is_some_and(|v| v.len() == 64));
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace("\"unsupported\"", "\"new_value\""),
    )?;
    let changed = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_ne!(first_hash, changed["additive"]["owner"]["evaluated_sha256"]);
    assert_eq!(
        changed["additive"]["field"]["allowed_values"][4],
        "new_value"
    );
    Ok(())
}

#[test]
fn consultation_refuses_duplicate_owners_even_with_identical_vocabulary() -> Result<(), Error> {
    let fixture = Fixture::new(true)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let result = consultation::field(&catalogue, &fixture.docs()?, "records/query", FIELD);
    assert!(
        result.is_err(),
        "duplicate owners must not produce a usable definition"
    );
    Ok(())
}

#[test]
fn consultation_refuses_invalid_owner_bindings_and_types() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    for invalid in [
        OWNER.replace("instantiated_as=\"query\"", "instantiated_as=\"other\""),
        OWNER.replace("type=\"keyword\"", "type=\"unsigned_magic\""),
    ] {
        fs::write(fixture.0.join("catalogue/owner.ncl"), invalid)?;
        assert!(consultation::field(&catalogue, &docs, "records/query", FIELD).is_err());
    }
    Ok(())
}

#[test]
fn consultation_keeps_missing_owners_and_official_ecs_distinct() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    let missing = consultation::field(
        &catalogue,
        &docs,
        "records/query",
        "ecspect.target.absent.id",
    )?;
    assert!(missing["native"].is_null());
    assert!(missing["additive"].is_null());
    assert_eq!(
        missing["documentation_status"],
        "native_definition_unavailable"
    );
    assert_eq!(missing["qualification"]["absence_means_forbidden"], false);
    let ecs = consultation::field(&catalogue, &docs, "records/query", "process.pid")?;
    assert_eq!(ecs["native"]["path"], "process.pid");
    assert!(ecs["additive"].is_null());
    assert_eq!(ecs["documentation_status"], "native_definition_available");
    Ok(())
}

#[test]
fn consultation_refreshes_imported_vocabulary_between_requests() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        "import \"vocabulary.ncl\"",
    )?;
    fs::write(fixture.0.join("catalogue/vocabulary.ncl"), OWNER)?;
    let first = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    // Changing only an import must invalidate both the exposed values and hash.
    fs::write(
        fixture.0.join("catalogue/vocabulary.ncl"),
        OWNER.replace("\"unsupported\"", "\"9007199254740993\""),
    )?;
    let second = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_ne!(
        first["additive"]["owner"]["evaluated_sha256"],
        second["additive"]["owner"]["evaluated_sha256"]
    );
    assert_eq!(
        second["additive"]["field"]["allowed_values"][4],
        "9007199254740993"
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn consultation_rechecks_owner_module_boundary_after_catalogue_load() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    fs::write(fixture.0.join("outside.ncl"), OWNER)?;
    fs::remove_file(fixture.0.join("catalogue/owner.ncl"))?;
    std::os::unix::fs::symlink("../outside.ncl", fixture.0.join("catalogue/owner.ncl"))?;
    assert!(matches!(
        consultation::field(&catalogue, &docs, "records/query", FIELD),
        Err(Error::Invalid(message)) if message.contains("module escapes catalogue")
    ));
    Ok(())
}

#[test]
fn consultation_bounds_owner_sources_and_the_complete_additive_result() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    // A valid authored string survives verbatim; the whole response remains bounded.
    let small = "x".repeat(4096);
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace("unsupported", &small),
    )?;
    let accepted = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_eq!(accepted["additive"]["field"]["allowed_values"][4], small);
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace("unsupported", &"x".repeat(1_048_576)),
    )?;
    assert!(matches!(
        consultation::field(&catalogue, &docs, "records/query", FIELD),
        Err(Error::Json(_))
    ));
    // Source depth is rejected before typed decoding, independently of result size.
    let deep = format!("{}0{}", "[".repeat(66), "]".repeat(66));
    fs::write(fixture.0.join("catalogue/owner.ncl"), deep)?;
    assert!(
        matches!(consultation::field(&catalogue, &docs, "records/query", FIELD),
        Err(Error::Invalid(message)) if message.contains("source exceeds node/depth budget"))
    );
    Ok(())
}

#[test]
fn consultation_and_validator_keep_global_and_selected_vocabularies_distinct() -> Result<(), Error>
{
    use ecspect_core::{raw_document::RawDocument, validation::SchemaCompiler};
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let owner = match catalogue.typed_definition("objects/query")? {
        Definition::ExtensionObject(object) => object,
        _ => return Err(Error::Invalid("unexpected fixture kind".into())),
    };
    let record = match catalogue.typed_definition("records/query")? {
        Definition::Record(record) => record,
        _ => return Err(Error::Invalid("unexpected record kind".into())),
    };
    let compiler = SchemaCompiler::new(BTreeMap::from([("objects/query".into(), owner)]))?;
    let selected = compiler.compile(record.schema)?;
    let global_only = compiler.compile(serde_json::from_value(
        json!({"format_version":1,"fields":{FIELD:{"cardinality":"scalar"}}}),
    )?)?;
    for value in [
        "exists",
        "partial",
        "not_found",
        "error",
        "unsupported",
        "invalid",
    ] {
        let text = format!(r#"{{"ecspect":{{"target":{{"query":{{"result":"{value}"}}}}}}}}"#);
        let raw = RawDocument::parse(text.as_bytes())?;
        assert_eq!(
            global_only.validate(&raw).is_empty(),
            value != "invalid",
            "global: {value}"
        );
        assert_eq!(
            selected.validate(&raw).is_empty(),
            value == "exists",
            "selected: {value}"
        );
    }
    // Structural acceptance of a value above still carries no source justification.
    let result = consultation::field(&catalogue, &fixture.docs()?, "records/query", FIELD)?;
    assert_eq!(result["qualification"]["semantic_mapping"], "not_evaluated");
    Ok(())
}

#[test]
fn consulted_real_query_vocabulary_is_enforced_by_the_native_validator() -> Result<(), Error> {
    use ecspect_core::{raw_document::RawDocument, validation::SchemaCompiler};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let owner = match catalogue.typed_definition("objects/extensions/query_result_metadata")? {
        Definition::ExtensionObject(object) => object,
        _ => return Err(Error::Invalid("unexpected real owner kind".into())),
    };
    let compiler = SchemaCompiler::new(BTreeMap::from([(
        "objects/extensions/query_result_metadata".into(),
        owner,
    )]))?;
    let plan = compiler.compile(serde_json::from_value(json!({"format_version":1,
        "fields":{FIELD:{"cardinality":"scalar","required":true}}}))?)?;
    for value in [
        "exists",
        "partial",
        "not_found",
        "error",
        "unsupported",
        "invented",
    ] {
        let text = format!(r#"{{"ecspect":{{"target":{{"query":{{"result":"{value}"}}}}}}}}"#);
        assert_eq!(
            plan.validate(&RawDocument::parse(text.as_bytes())?)
                .is_empty(),
            value != "invented",
            "{value}"
        );
    }
    // Deliberately a field-level check: this does not certify a complete State
    // event or justify inferring a permitted value from any source log.
    Ok(())
}

#[test]
fn consultation_reloads_manifest_for_owners() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    let path = fixture.0.join("catalogue/manifest.ncl");
    let manifest = fs::read_to_string(&path)?;
    fs::write(
        fixture.0.join("catalogue/second.ncl"),
        OWNER.replace("query_result_metadata", "second_query_metadata"),
    )?;
    fs::write(
        &path,
        manifest.replace(
            "}]}",
            r#"},{id="objects/second",kind="extension_object",module="second.ncl"}]}"#,
        ),
    )?;
    assert!(
        consultation::field(&catalogue, &docs, "records/query", FIELD).is_err(),
        "same handle must see a newly declared competing owner"
    );
    Ok(())
}

#[test]
fn consultation_reloads_manifest_for_selected_definition() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    let path = fixture.0.join("catalogue/manifest.ncl");
    let manifest = fs::read_to_string(&path)?;
    fs::write(
        fixture.0.join("catalogue/changed.ncl"),
        r#"{record="query",schema={format_version=1,
            fields={"ecspect.target.query.result"={required=true}}}}"#,
    )?;
    fs::write(&path, manifest.replace("record.ncl", "changed.ncl"))?;
    let changed = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_eq!(changed["definition"]["module"], "changed.ncl");
    assert_eq!(changed["declarations"][0]["rule"]["required"], true);
    Ok(())
}

#[test]
fn consultation_exposes_authored_field_meaning_and_refreshes_its_provenance() -> Result<(), Error> {
    let fixture = Fixture::new(false)?;
    let catalogue = Catalogue::load(&fixture.0)?;
    let docs = fixture.docs()?;
    let first = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_eq!(
        first["additive"]["documentation_status"],
        "description_not_authored"
    );
    assert!(first["additive"]["field"].get("description").is_none());
    let text = "Observed query result; not the termination status of a process.";
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace(
            "type=\"keyword\"",
            &format!(
                "type=\"keyword\",description={}",
                serde_json::to_string(text)?
            ),
        ),
    )?;
    let described = consultation::field(&catalogue, &docs, "records/query", FIELD)?;
    assert_eq!(described["additive"]["field"]["description"], text);
    assert_eq!(
        described["additive"]["documentation_status"],
        "description_authored"
    );
    assert_eq!(
        described["additive"]["field"]["allowed_values"],
        first["additive"]["field"]["allowed_values"]
    );
    assert_eq!(described["declarations"], first["declarations"]);
    assert_ne!(
        described["additive"]["owner"]["evaluated_sha256"],
        first["additive"]["owner"]["evaluated_sha256"]
    );
    assert_eq!(
        described["qualification"]["semantic_mapping"],
        "not_evaluated"
    );
    assert_eq!(
        described["qualification"]["plan_admission"],
        "not_evaluated"
    );
    fs::write(
        fixture.0.join("catalogue/owner.ncl"),
        OWNER.replace("type=\"keyword\"", "type=\"keyword\",description=42"),
    )?;
    assert!(matches!(
        consultation::field(&catalogue, &docs, "records/query", FIELD),
        Err(Error::Definition { .. })
    ));
    Ok(())
}

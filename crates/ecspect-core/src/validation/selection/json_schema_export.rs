//! Preserve compiled source positions without evaluating or reloading declarations.
use super::super::json_schema_export::{
    Json, combine, data, object, place, raw_schema, unclassified,
};
use super::*;
fn overlay_schema(overlay: &Overlay) -> Result<Json, Error> {
    let mut clauses = vec![raw_schema(overlay.requirements.export_json_schema()?)?];
    if let Some(fields) = &overlay.fields {
        clauses.push(raw_schema(fields.export_json_schema()?)?);
    }
    combine("allOf", clauses)
}
impl ValidationPlan {
    /// Export this exact compiled selection, retaining source and package bindings.
    /// Native-check annotations remain scoped to their component's source index.
    /// This is neither producer semantic proof nor a publication/release receipt.
    /// No source I/O occurs; publication still needs its existing freshness checks.
    ///
    /// # Errors
    /// Refuses pending relation descriptors or serialization errors.
    pub fn export_json_schema(&self) -> Result<String, Error> {
        let mut components = Vec::new();
        for component in &self.components {
            let (kind, schema) = match &component.check {
                Check::Event { plan, activity } => (
                    "event",
                    combine(
                        "allOf",
                        vec![
                            raw_schema(plan.export_json_schema()?)?,
                            place(
                                "ecspect.activity",
                                object([("const", data(activity)?)])?,
                                true,
                            )?,
                        ],
                    )?,
                ),
                Check::Record(plan) => ("record", raw_schema(plan.export_json_schema()?)?),
                Check::Profile(overlay) => ("profile", overlay_schema(overlay)?),
                Check::State { overlay, kind } => (
                    "state",
                    combine(
                        "allOf",
                        vec![
                            overlay_schema(overlay)?,
                            unclassified()?,
                            place("event.kind", object([("const", data(kind)?)])?, true)?,
                        ],
                    )?,
                ),
            };
            components.push(object([
                ("allOf", data(&[schema])?),
                ("x-ecspect-source-index", data(&component.source)?),
                ("x-ecspect-component", data(kind)?),
            ])?);
        }
        let mut document = BTreeMap::from([
            (
                "$schema",
                data("https://json-schema.org/draft/2020-12/schema")?,
            ),
            ("allOf", data(&components)?),
            (
                "x-ecspect-sources",
                data(&self.sources().collect::<Vec<_>>())?,
            ),
            ("x-ecspect-native-validation-required", data(&true)?),
            ("x-ecspect-semantic-status", data("not_evaluated")?),
            (
                "x-ecspect-catalogue-advisories",
                data(
                    &self
                        .composition()
                        .map_or(&[][..], Composition::deprecations),
                )?,
            ),
        ]);
        if let Some(composition) = self.composition() {
            document.insert(
                "x-ecspect-composition",
                object([
                    (
                        "receipt_sha256",
                        data(composition.source_receipt_fingerprint())?,
                    ),
                    ("base_fingerprint", data(composition.base_fingerprint())?),
                    ("catalogue_version", data(composition.catalogue_version())?),
                    ("release_id", data(composition.release_id())?),
                    ("packages", data(composition.packages())?),
                ])?,
            );
        }
        Ok(data(&document)?.get().to_owned())
    }
}

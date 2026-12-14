use super::*;
use crate::model::fields::{ConditionalFields, TaggedVariant, VariantCase};

pub(super) struct Variant {
    pub(super) field: String,
    pub(super) required: bool,
    pub(super) cases: BTreeMap<String, Body>,
    pub(super) untagged: Option<Box<Body>>,
}
impl SchemaCompiler {
    pub(super) fn value_variants(
        &self,
        prefix: &str,
        variants: Vec<TaggedVariant>,
        common: &Body,
        scope: &CompileScope,
    ) -> Result<Vec<Variant>, Error> {
        let mut selectors: BTreeSet<_> = common.variants.iter().map(|v| v.field.clone()).collect();
        let mut out = Vec::new();
        for variant in variants {
            if !selectors.insert(variant.field.clone()) {
                return Err(invalid(prefix, "duplicate structural/value selector"));
            }
            for case in variant.cases.values().chain(variant.untagged.iter()) {
                if case.variant.is_some() {
                    return Err(invalid(
                        prefix,
                        "value variant cannot add structural variants",
                    ));
                }
                for relative in case.fields.keys().chain(case.forbidden.iter()) {
                    if !common
                        .fields
                        .get(relative)
                        .is_some_and(|f| f.value_refinement)
                    {
                        return Err(invalid(
                            relative,
                            "value variants only refine declared common primitive fields",
                        ));
                    }
                }
                if case.fields.values().any(|r| {
                    r.raw_type.is_some()
                        || r.presence.is_some()
                        || r.variant.is_some()
                        || !r.value_variants.is_empty()
                        || !r.variant_counts.is_empty()
                        || !r.fields.is_empty()
                }) {
                    return Err(invalid(prefix, "value variant cannot change structure"));
                }
            }
            out.push(self.variant(prefix, variant, common, scope)?);
        }
        Ok(out)
    }
    pub(super) fn presence_conditions(
        &self,
        conditions: BTreeMap<String, ConditionalFields>,
        common: &Body,
        scope: &CompileScope,
    ) -> Result<Vec<(String, Body)>, Error> {
        conditions.into_iter().map(|(trigger,condition)| {
            self.checked_route("",&trigger,scope)?;
            if common.field_at(&trigger).is_none() || condition.fields.is_empty() || condition.fields.keys().any(|p|!common.fields.contains_key(p)) {
                return Err(invalid(&trigger,"if_present requires a common trigger and refinements of declared root fields"));
            }
            let fields=self.fields("",condition.fields,&mut scope.branch())?;
            let mut body=Body {fields,..Body::default()};
            body.inherit_presence(common)?;
            Ok((trigger,body))
        }).collect()
    }
    pub(super) fn variant(
        &self,
        prefix: &str,
        variant: TaggedVariant,
        common: &Body,
        scope: &CompileScope,
    ) -> Result<Variant, Error> {
        let path = self.checked_route(prefix, &variant.field, scope)?;
        let field = common
            .fields
            .get(&variant.field)
            .ok_or_else(|| invalid(&path, "variant selector must be a declared local field"))?;
        if !field.selector
            || variant.cases.is_empty()
            || (variant.required && variant.untagged.is_some())
        {
            return Err(invalid(
                &path,
                "variant needs an explicit keyword scalar, cases, and consistent missing-tag policy",
            ));
        }
        let mut cases = BTreeMap::new();
        for (tag, case) in variant.cases {
            if tag.trim().is_empty()
                || (!field.values.is_empty()
                    && !field.values.contains(&Literal::String(tag.clone())))
            {
                return Err(invalid(
                    &path,
                    "variant case is outside selector vocabulary",
                ));
            }
            cases.insert(tag, self.case(prefix, case, scope)?);
        }
        let untagged = variant
            .untagged
            .map(|case| self.case(prefix, case, scope).map(Box::new))
            .transpose()?;
        Ok(Variant {
            field: variant.field,
            required: variant.required,
            cases,
            untagged,
        })
    }
    fn case(&self, prefix: &str, case: VariantCase, scope: &CompileScope) -> Result<Body, Error> {
        let mut scope = scope.branch();
        let mut body = Body {
            fields: self.fields(prefix, case.fields, &mut scope)?,
            any_of: case.any_of,
            one_of: case.one_of,
            not_together: case.not_together,
            dependencies: case.dependent_any_of,
            forbidden: self.forbidden(prefix, case.forbidden, &scope)?,
            ..Body::default()
        };
        body.check_groups(prefix)?;
        body.value_dependencies = values::compile(case.dependent_values, &body)?;
        if let Some(variant) = case.variant {
            body.variants
                .push(self.variant(prefix, *variant, &body, &scope)?);
        }
        Ok(body)
    }
    pub(super) fn forbidden(
        &self,
        prefix: &str,
        paths: Vec<String>,
        scope: &CompileScope,
    ) -> Result<Vec<ForbiddenField>, Error> {
        let mut seen = BTreeSet::new();
        let mut fields = Vec::new();
        for relative in &paths {
            let path = self.checked_route(prefix, relative, scope)?;
            if !seen.insert(relative) {
                return Err(invalid(&path, "duplicate forbidden field"));
            }
            let removed = path.rsplit_once('.').is_some_and(|(parent, _)| {
                parent.split('.').any(|part| part == "ecspect")
                    && self.extensions.keys().any(|known| {
                        known
                            .rsplit_once('.')
                            .is_some_and(|(known_parent, _)| known_parent == parent)
                    })
            });
            let key_boundary = match self.field(&path, FieldRule::default(), &mut scope.branch()) {
                Ok(field) => field.key_boundary,
                // Retired custom paths can intentionally lack a current type.
                // Only their explicit name is admitted; contents stay literal.
                Err(_) if removed => KeyBoundary::Opaque,
                Err(error) => return Err(error),
            };
            fields.push(ForbiddenField {
                path: relative.clone(),
                key_boundary,
            });
        }
        Ok(fields)
    }
}
impl Variant {
    pub(super) fn observable_projection(&self, node: RawNode<'_>, path: &str) -> Result<bool, ()> {
        let body = match lookup(node, &self.field)? {
            Some(tag) => Some(self.cases.get(tag.string().ok_or(())?).ok_or(())?),
            None if self.required => return Err(()),
            None => self.untagged.as_deref(),
        };
        body.map_or(Ok(false), |body| body.observable_projection(node, path))
    }

    pub(super) fn admits_projection_scalar(
        &self,
        path: &str,
        value: RawNode<'_>,
        check_all_branches: bool,
        allow_array_parents: bool,
    ) -> bool {
        if self.field == path
            && value
                .string()
                .is_none_or(|tag| !self.cases.contains_key(tag))
        {
            return false;
        }
        if !check_all_branches {
            // A projected selector determines its own branch. Other selectors
            // remain contextual and are checked on the complete candidate.
            return self.field != path
                || value
                    .string()
                    .and_then(|tag| self.cases.get(tag))
                    .is_some_and(|body| {
                        body.admits_projection_scalar(path, value, false, allow_array_parents)
                    });
        }
        self.cases.values().all(|b| {
            b.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
        }) && self.untagged.as_ref().is_none_or(|b| {
            b.admits_projection_scalar(path, value, check_all_branches, allow_array_parents)
        })
    }

    pub(super) fn inherit_presence(&mut self, common: &Body) -> Result<(), Error> {
        for body in self.cases.values_mut() {
            body.inherit_presence(common)?;
        }
        if let Some(body) = &mut self.untagged {
            body.inherit_presence(common)?;
        }
        Ok(())
    }

    pub(super) fn validate(
        &self,
        node: RawNode<'_>,
        path: &str,
        out: &mut Vec<Diagnostic>,
        fresh_root: Option<&str>,
    ) {
        match lookup(node, &self.field) {
            Ok(Some(tag)) => {
                if let Some(body) = tag.string().and_then(|tag| self.cases.get(tag)) {
                    body.validate_presence(node, path, out, fresh_root);
                } else {
                    diagnostic(
                        out,
                        "variant",
                        &pointer(path, &self.field),
                        "unknown or invalid supplied variant tag",
                    );
                }
            }
            Ok(None) if !self.required => {
                if let Some(body) = &self.untagged {
                    body.validate_presence(node, path, out, fresh_root);
                }
            }
            _ => diagnostic(
                out,
                "variant",
                &pointer(path, &self.field),
                "required variant selector is missing or malformed",
            ),
        }
    }
}

impl Variant {
    pub(super) fn flat_key_bodies(&self) -> impl Iterator<Item = &Body> {
        self.cases.values().chain(self.untagged.as_deref())
    }
}

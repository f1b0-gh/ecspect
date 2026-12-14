//! Exact optional UID companion agreement within the independently proven owner.
use super::{ReferenceChainVerification, ValueKind, controls};
use crate::{
    Error,
    conversion::{AssociationVerification, Rule, invalid, uid_pair},
    raw_document::{RawDocument, RawNode},
    validation::{NativeReferenceChain, NativeReferenceLink, ValidationPlan},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceUidEncoding {
    Number,
    LongDecimal,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReferenceUidNumeric {
    pub encoding: ReferenceUidEncoding,
    pub links: Vec<NativeReferenceLink>,
}

pub(super) struct Prepared {
    chain: NativeReferenceChain,
    encoding: ReferenceUidEncoding,
    uid_required: bool,
    numeric_required: bool,
}
impl Prepared {
    pub(super) fn compile(
        spec: &ReferenceUidNumeric,
        reference: &Value,
        owner: &str,
        plan: &ValidationPlan,
        anchor: &str,
        rules: &[Rule],
    ) -> Result<Self, Error> {
        let attrs = &reference["objects"][owner]["attributes"];
        if !uid_pair::pair_attributes(attrs) {
            return Err(invalid(
                "numeric UID agreement requires declared scalar string uid / long uid_numeric",
            ));
        }
        let kind = match spec.encoding {
            ReferenceUidEncoding::Number => ValueKind::Integer,
            ReferenceUidEncoding::LongDecimal => ValueKind::Text,
        };
        Ok(Self {
            chain: controls(plan, anchor, &spec.links, rules, true, None, kind)?,
            encoding: spec.encoding,
            uid_required: attrs["uid"]["requirement"] == "required",
            numeric_required: attrs["uid_numeric"]["requirement"] == "required",
        })
    }

    fn source_value(&self, owner: RawNode<'_>) -> Result<Option<i64>, Error> {
        let [_, numeric] = uid_pair::checked_values(
            owner,
            self.uid_required,
            self.numeric_required,
        )
        .map_err(|_| {
            invalid("numeric UID requires an exact signed long and its textual uid companion")
        })?;
        Ok(numeric
            .and_then(|value| value.number())
            .and_then(|value| value.as_i64()))
    }

    pub(super) fn validate_source(&self, owner: RawNode<'_>) -> Result<(), Error> {
        self.source_value(owner).map(|_| ())
    }

    pub(super) fn verify(
        &self,
        source: RawNode<'_>,
        source_pointer: &str,
        context: &RawDocument<'_>,
        anchor: &str,
        result: &mut AssociationVerification,
    ) -> Result<(), Error> {
        let Some(number) = self.source_value(source)? else {
            return Ok(());
        };
        let found = self.chain.resolve(context, anchor)?;
        let agrees = match self.encoding {
            ReferenceUidEncoding::Number => {
                found
                    .value
                    .and_then(|v| v.number())
                    .and_then(|n| n.as_i64())
                    == Some(number)
            }
            ReferenceUidEncoding::LongDecimal => found
                .value
                .and_then(|v| v.string())
                .is_some_and(|text| text == number.to_string()),
        };
        if !agrees {
            return Err(invalid(
                "numeric UID disagrees with its exact native reference value",
            ));
        }
        // This is an additional agreement about the already-proven UID. The
        // same native field may encode both its text and numeric representations.
        // Keep the ordinary identity bijection unchanged and retain this evidence
        // in the bounded reference-chain trace instead.
        result.reference_chains.push(ReferenceChainVerification {
            source: format!("{source_pointer}/uid_numeric"),
            anchor: anchor.to_owned(),
            references: found.references,
            target: Some(found.pointer),
        });
        Ok(())
    }
}

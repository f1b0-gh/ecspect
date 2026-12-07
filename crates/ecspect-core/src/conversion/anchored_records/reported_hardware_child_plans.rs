//! Use the existing typed child writer below an independently selected host.

use super::{
    AnchoredChildCollection, Error, RawDocument, RecordPair, Refusal, ValidationPlan, children,
    invalid, linked,
};
use crate::raw_document::RawNode;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::conversion) struct HardwareChildPlans {
    declarations: Vec<AnchoredChildCollection>,
    plans: Vec<children::Prepared>,
}

impl HardwareChildPlans {
    pub(in crate::conversion) fn compile(
        declarations: Vec<AnchoredChildCollection>,
        reference: &Value,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        if declarations.iter().any(|item| {
            !item.children.is_empty()
                || !item.linked_records.is_empty()
                || !item.urls.is_empty()
                || item.enumerations.iter().any(|rule| {
                    !matches!(
                        rule.label_policy,
                        crate::conversion::EnumerationLabelPolicy::RequireCaption
                    )
                })
                || item.source_singleton.is_some()
                || item.collection_reference.is_some()
        }) {
            return Err(invalid(
                "hardware child plans require inline records with strict source captions",
            ));
        }
        let mut remaining = linked::MAX_DECLARATIONS;
        children::check(
            &declarations,
            &mut BTreeSet::new(),
            &mut BTreeSet::new(),
            1,
            &mut remaining,
        )?;
        let plans = declarations
            .iter()
            .map(|item| {
                children::Prepared::compile(
                    item,
                    "device_hw_info",
                    "device.hw_info",
                    "ecspect.target.host_observation.hardware",
                    reference,
                    "config_state",
                    std::slice::from_ref(native),
                )
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            declarations,
            plans,
        })
    }

    pub(in crate::conversion) fn has_array(&self, source: &str, target: &str) -> bool {
        self.declarations.iter().any(|rule| {
            !rule.scalar && rule.source_collection == source && rule.target_collection == target
        })
    }

    pub(in crate::conversion) fn sources(&self) -> impl Iterator<Item = &str> {
        self.declarations
            .iter()
            .flat_map(AnchoredChildCollection::source_fields)
    }

    pub(in crate::conversion) fn describe(
        declarations: &[AnchoredChildCollection],
        reference: &Value,
        result: &mut BTreeMap<String, String>,
    ) -> Result<(), Error> {
        children::descriptions(
            declarations,
            "device_hw_info",
            "device.hw_info",
            reference,
            result,
        )
    }

    pub(in crate::conversion) fn write(
        &self,
        hardware: RawNode<'_>,
        pointers: (&str, &str),
        context: (&ValidationPlan, &RawDocument<'_>),
        output: (
            &mut Map<String, Value>,
            &mut Vec<RecordPair>,
            &mut Vec<String>,
        ),
        budget: &mut usize,
    ) -> Result<(), Refusal> {
        if self.declarations.is_empty() {
            return Ok(());
        }
        let (native, original) = context;
        let (values, fields, unconverted) = output;
        let mut state = children::Construction::new(linked::Construction::new_fresh(
            Vec::new(),
            native,
            original,
            original,
        )?);
        for (item, plan) in self.declarations.iter().zip(&self.plans) {
            plan.build(
                item,
                hardware,
                pointers,
                (values, fields),
                &mut state,
                budget,
            )?;
        }
        unconverted.extend(state.unconverted);
        Ok(())
    }
}

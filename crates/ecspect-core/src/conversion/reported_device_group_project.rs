//! Project both reported Device group roles as one validated context edit.

use super::{
    Error, Refusal,
    anchored_records::{AnchoredLinkedRecord, RecordPair, owned_attachments},
};
use crate::{
    raw_document::{Limits, RawDocument, RawNode},
    reported_device_owner::match_config_state,
    validation::ValidationPlan,
};
use serde_json::Value;

const OWNER_PATH: &str = "ecspect.target.host_observation";

pub(crate) struct GroupPlan {
    attachments: owned_attachments::Plan,
}

impl GroupPlan {
    pub(crate) fn compile(
        declarations: Vec<AnchoredLinkedRecord>,
        reference: &Value,
        class: &str,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        Ok(Self {
            attachments: owned_attachments::Plan::compile(
                declarations,
                Vec::new(),
                ("device", "device", class),
                (OWNER_PATH, &[("native_scope", Some("primary"))]),
                reference,
                native,
            )?,
        })
    }

    pub(crate) fn project(
        &self,
        device: RawNode<'_>,
        context: &RawDocument<'_>,
        native: &ValidationPlan,
    ) -> Result<(String, Vec<RecordPair>), Refusal> {
        let pointer =
            match_config_state(native, context, device).map_err(|_| Refusal::Association)?;
        let input = context
            .write_compact()
            .map_err(|_| Refusal::Representation)?;
        let mut transaction = self.attachments.transaction(native, context, None, true)?;
        let mut fields = Vec::new();
        let mut budget = Limits::default().max_bytes;
        transaction.project(
            device,
            ("/device", pointer),
            false,
            &mut fields,
            &mut budget,
        )?;
        let (output, _) = transaction.publish(native, input)?;
        if !native
            .validate_raw(output.as_bytes())
            .map_err(|_| Refusal::Representation)?
            .structure_valid()
        {
            return Err(Refusal::TargetInvalid);
        }
        Ok((output, fields))
    }
}

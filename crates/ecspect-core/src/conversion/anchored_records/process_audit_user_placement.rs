//! Select a new occurrence in the related-user pool without moving existing entries.
use crate::{
    conversion::Refusal,
    raw_document::{Kind, RawNode},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AuditUserPlacement {
    NewRelatedObject,
    NewUserArray,
    AppendUser(usize),
    AppendRelatedObject(usize),
}

impl AuditUserPlacement {
    pub(crate) fn for_context(
        context: RawNode<'_>,
        owner: &str,
        member: &str,
    ) -> Result<Self, Refusal> {
        if context.kind() != Kind::Object || context.get(&format!("{owner}.{member}")).is_some() {
            return Err(Refusal::ContextShape);
        }
        let Some(pool) = context.get(owner) else {
            return Ok(Self::NewRelatedObject);
        };
        match pool.kind() {
            Kind::Array => Ok(Self::AppendRelatedObject(
                pool.items().ok_or(Refusal::ContextShape)?.len(),
            )),
            Kind::Object => match pool.get(member) {
                None => Ok(Self::NewUserArray),
                Some(users) => Ok(Self::AppendUser(
                    users.items().ok_or(Refusal::ContextShape)?.len(),
                )),
            },
            _ => Err(Refusal::ContextShape),
        }
    }

    pub(crate) fn pointer(self, owner: &str, member: &str) -> String {
        let owner = owner.replace('~', "~0").replace('/', "~1");
        let member = member.replace('~', "~0").replace('/', "~1");
        match self {
            Self::NewRelatedObject | Self::NewUserArray => format!("/{owner}/{member}/0"),
            Self::AppendUser(index) => format!("/{owner}/{member}/{index}"),
            Self::AppendRelatedObject(index) => format!("/{owner}/{index}/{member}/0"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Error, raw_document::RawDocument};

    #[test]
    fn preserves_every_previous_related_occurrence() -> Result<(), Error> {
        for (json, shape, pointer) in [
            (
                "{}",
                AuditUserPlacement::NewRelatedObject,
                "/related/user/0",
            ),
            (
                r#"{"related":{"ip":["192.0.2.1"]}}"#,
                AuditUserPlacement::NewUserArray,
                "/related/user/0",
            ),
            (
                r#"{"related":{"user":["42","42"]}}"#,
                AuditUserPlacement::AppendUser(2),
                "/related/user/2",
            ),
            (
                r#"{"related":[{"user":["42"]},{"ip":["192.0.2.1"]}]}"#,
                AuditUserPlacement::AppendRelatedObject(2),
                "/related/2/user/0",
            ),
        ] {
            let document = RawDocument::parse(json.as_bytes())?;
            let placement = AuditUserPlacement::for_context(document.root(), "related", "user")
                .map_err(|why| {
                    Error::Invalid(format!("Invalid audit user test context: {why:?}"))
                })?;
            assert_eq!(placement, shape);
            assert_eq!(placement.pointer("related", "user"), pointer);
        }
        Ok(())
    }

    #[test]
    fn refuses_ambiguous_or_invalid_related_shapes() -> Result<(), Error> {
        for json in [
            "[]",
            r#"{"related":"not an object"}"#,
            r#"{"related":{"user":"42"}}"#,
            r#"{"related.user":["42"]}"#,
        ] {
            let document = RawDocument::parse(json.as_bytes())?;
            assert!(matches!(
                AuditUserPlacement::for_context(document.root(), "related", "user"),
                Err(Refusal::ContextShape)
            ));
        }
        Ok(())
    }
}

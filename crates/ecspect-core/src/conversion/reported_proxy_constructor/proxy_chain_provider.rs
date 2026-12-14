//! Preserve each reported provider with an organization owned by its proxy occurrence.
use super::{Error, RawNode, Value};
use serde_json::json;

pub(super) const LINKS: [(&str, &str); 3] = [
    ("mac_vendor", "proxy_nic_vendor_link"),
    ("isp", "proxy_isp_link"),
    ("isp_org", "proxy_isp_organization_link"),
];

pub(super) fn handles(name: &str) -> bool {
    LINKS.iter().any(|(source, _)| *source == name)
}

pub(super) fn check_source(attributes: &Value) -> Result<(), Error> {
    for (name, _) in LINKS {
        let field = &attributes[name];
        if field["type"] != "string_t"
            || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(Error::Invalid(format!(
                "expected a scalar proxy provider at {name}"
            )));
        }
    }
    Ok(())
}

pub(super) struct Providers {
    base: Option<usize>,
    pub(super) organizations: Vec<Value>,
    pub(super) links: [Vec<Value>; 3],
}

impl Providers {
    pub(super) fn new(original: Option<&Value>) -> Self {
        let base = match original {
            None => Some(0),
            Some(Value::Object(_)) => Some(1),
            Some(Value::Array(organizations)) => Some(organizations.len()),
            Some(_) => None,
        };
        Self {
            base,
            organizations: Vec::new(),
            links: Default::default(),
        }
    }

    pub(super) fn append(
        &mut self,
        node: RawNode<'_>,
        source: &str,
        related: usize,
    ) -> Result<(), Error> {
        for ((field, _), links) in LINKS.into_iter().zip(&mut self.links) {
            let Some(value) = node.get(field) else {
                continue;
            };
            let name = value.string().ok_or_else(|| {
                Error::Invalid(format!("expected provider text at {source}/{field}"))
            })?;
            let base = self
                .base
                .ok_or_else(|| Error::Invalid("expected an organization object or array".into()))?;
            let index = base
                .checked_add(self.organizations.len())
                .ok_or_else(|| Error::Invalid("organization occurrence count overflow".into()))?;
            self.organizations.push(json!({
                "name": name,
                "ecspect": {"context":{"role":"proxy_provider"}}
            }));
            links.push(json!({
                "proxy_ref":format!("/related/{related}"),
                "organization_ref":format!("/organization/{index}")
            }));
        }
        Ok(())
    }
}

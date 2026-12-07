use super::{Error, array, count, invalid, text, unique_refs};
use crate::crosswalk::{resolve_source, scope::DeliveryScope};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn collect<'a>(
    row: &'a Value,
    source: &Value,
    scope: &DeliveryScope,
    references: &mut BTreeMap<&'a str, BTreeSet<u64>>,
) -> Result<(), Error> {
    let Some(claims) = row["source_resolution"].get("inherited_attributes") else {
        return Ok(());
    };
    let resolution = resolve_source(source, text(&row["source"])?).map_err(invalid)?;
    if resolution["canonical"] != row["canonical"]
        || resolution.get("inherited_attributes") != Some(claims)
    {
        return Err(invalid(
            "inherited mapping differs from the pinned OCSF source",
        ));
    }
    let id = count(&row["id"])?;
    for attribute in array(claims)? {
        let canonical = text(&attribute["canonical"])?;
        if scope.attribute_reason(canonical).is_none() {
            references.entry(canonical).or_default().insert(id);
        }
    }
    Ok(())
}

pub(super) fn check_links(
    item: &Value,
    mut direct: BTreeSet<u64>,
    inherited: BTreeSet<u64>,
) -> Result<(), Error> {
    let partitioned = !inherited.is_empty()
        || item.get("direct_mapping_rows").is_some()
        || item.get("inherited_mapping_rows").is_some();
    if partitioned
        && (unique_refs(&item["direct_mapping_rows"])? != direct
            || unique_refs(&item["inherited_mapping_rows"])? != inherited)
    {
        return Err(invalid(
            "source inventory misclassifies direct or inherited links",
        ));
    }
    direct.extend(inherited);
    if unique_refs(&item["mapping_rows"])? != direct {
        return Err(invalid(
            "source inventory omits or duplicates verified links",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rechecks_inherited_owner_and_partitions_before_export() -> Result<(), Error> {
        let source = json!({"classes":{},"objects":{
            "child":{"extends":"parent","attributes":{"id":{"type":"string_t"}}},
            "parent":{"attributes":{"id":{"type":"string_t"}}}
        }});
        let scope = DeliveryScope::new(&source, crate::conversion::OcsfRelease::V1_9_0)?;
        let child = "objects.child.attributes.id";
        let parent = "objects.parent.attributes.id";
        let mut row = json!({"id":9,"source":"object:child.id","canonical":child,
            "source_resolution":{"inherited_attributes":[{"canonical":parent,"via":["child","parent"]}]}});
        let mut links = BTreeMap::new();
        collect(&row, &source, &scope, &mut links)?;
        assert_eq!(links.get(parent), Some(&BTreeSet::from([9])));
        let inherited = BTreeSet::from([9]);
        let direct = BTreeSet::from([4]);
        let mut item =
            json!({"mapping_rows":[4,9],"direct_mapping_rows":[4],"inherited_mapping_rows":[9]});
        check_links(&item, direct.clone(), inherited.clone())?;
        item["mapping_rows"] = json!([4, 9, 9]);
        assert!(check_links(&item, direct.clone(), inherited.clone()).is_err());
        item["mapping_rows"] = json!([4, 9]);
        item["direct_mapping_rows"] = json!([9]);
        item["inherited_mapping_rows"] = json!([4]);
        assert!(check_links(&item, direct, inherited).is_err());
        row["source_resolution"]["inherited_attributes"][0]["via"] = json!(["unrelated", "parent"]);
        assert!(collect(&row, &source, &scope, &mut BTreeMap::new()).is_err());
        Ok(())
    }
}

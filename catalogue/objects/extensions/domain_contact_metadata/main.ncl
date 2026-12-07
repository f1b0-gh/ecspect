let reuse = import "../../../library/ecs-reuse.ncl" in
let original = ({"name"="domain_contact_metadata","instantiated_as"="domain_contact","roles"=["target"],"state_graph"=false,"fields"=[{"path"="entity.target.ecspect.domain_contact.email","type"="keyword",},{"path"="entity.target.ecspect.domain_contact.phone","type"="keyword",},{"path"="entity.target.ecspect.domain_contact.type_label","type"="keyword",},{"path"="entity.target.ecspect.domain_contact.unmapped_type_code","type"="long",}],}) in
original & {fields | force = original.fields @ [
    reuse "entity.target.ecspect.domain_contact.geo.name" "threat.indicator.geo.name",
    reuse "entity.target.ecspect.domain_contact.geo.city_name" "threat.indicator.geo.city_name",
    reuse "entity.target.ecspect.domain_contact.geo.continent_name" "threat.indicator.geo.continent_name",
    reuse "entity.target.ecspect.domain_contact.geo.country_iso_code" "threat.indicator.geo.country_iso_code",
    reuse "entity.target.ecspect.domain_contact.geo.location" "threat.indicator.geo.location",
    reuse "entity.target.ecspect.domain_contact.geo.postal_code" "threat.indicator.geo.postal_code",
    reuse "entity.target.ecspect.domain_contact.geo.region_iso_code" "threat.indicator.geo.region_iso_code"
]}

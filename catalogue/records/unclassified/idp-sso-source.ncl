# Unclassified IdP identity and SSO/SCIM links reuse the maintained inventory definitions.
# Other inventory observations are not claimed by this conversion component.
let source = import "../../library/catalogue/discovery-bodies/cloud_resource_inventory/identity-providers.ncl" in
let owner = source.fields."ecspect.target.idp_source" in
let refs = source.record_references in
{
  fields = {"ecspect.target.idp_source" = {
    cardinality = owner.cardinality,
    any_of = owner.any_of,
    variant = owner.variant,
    fields = {
      binding = owner.fields.binding,
      service_ref = owner.fields.service_ref,
      uid_ref = owner.fields.uid_ref,
      name_ref = owner.fields.name_ref,
      sso_ref = owner.fields.sso_ref,
      scim_ref = owner.fields.scim_ref,
    },
  }},
  record_references = {
    inventory_idp_target_service_owner = refs.inventory_idp_target_service_owner,
    inventory_idp_target_service_uid_ref = refs.inventory_idp_target_service_uid_ref,
    inventory_idp_target_service_name_ref = refs.inventory_idp_target_service_name_ref,
    inventory_idp_origin_service_owner = refs.inventory_idp_origin_service_owner,
    inventory_idp_origin_service_uid_ref = refs.inventory_idp_origin_service_uid_ref,
    inventory_idp_origin_service_name_ref = refs.inventory_idp_origin_service_name_ref,
    inventory_idp_sso_ref = refs.inventory_idp_sso_ref,
    inventory_idp_scim_ref = refs.inventory_idp_scim_ref,
  },
}

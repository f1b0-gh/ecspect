# Apply the existing owner layout once, then add all reported User relationships.
let membership = import "reported-proxy-owner-groups.ncl" in
let organization = import "reported-proxy-owner-organization.ncl" in
let credential = import "reported-proxy-owner-credentials.ncl" in
let directory = import "reported-proxy-owner-directory.ncl" in
{
  schema = fun original =>
    directory.schema (credential.schema (organization.extend_schema (membership.schema original))),
  user_authority = fun original =>
    credential.user_authority
      (organization.extend_user_authority (membership.user_authority original)),
  group_authority = membership.group_authority,
  entity_authority = credential.entity_authority,
  organization_authority = organization.organization_authority,
}

let reported = import "../../../library/catalogue/finding-body/users/reported-user-layout.ncl" in
reported.extend_account_object (
{"name"="source_user_account","instantiated_as"="account","roles"=["target"],"state_graph"=false,"fields"=[{"path"="event.ecspect.user_source_observation.user.account.identity_layout","type"="keyword","allowed_values"=["associated_organization","associated_cloud_account","associated_cloud_project"],},{"path"="event.ecspect.user_source_observation.user.account.organization_ref","type"="keyword",},{"path"="event.ecspect.user_source_observation.user.account.cloud_account_ref","type"="keyword",},{"path"="event.ecspect.user_source_observation.user.account.cloud_project_ref","type"="keyword",}],"within"=["user_source_observation","source_user_observation"],}
)

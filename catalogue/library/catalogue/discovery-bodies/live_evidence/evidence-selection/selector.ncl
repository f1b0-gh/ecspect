# Complete evidence selector; named branches retain their original order.
let c = import "../../../../composition.ncl" in
let evidence_selection_kernel_component = (import "executable-subjects.ncl")."kernel" in
let evidence_selection_file_component = (import "storage-subjects.ncl")."file" in
let evidence_selection_folder_component = (import "storage-subjects.ncl")."folder" in
let evidence_selection_admin_group_component = import "admin_group.ncl" in
let evidence_selection_job_component = import "job.ncl" in
let evidence_selection_module_component = (import "executable-subjects.ncl")."module" in
let evidence_selection_network_connection_component = import "network_connection.ncl" in
let evidence_selection_network_interfaces_component = import "network_interfaces.ncl" in
let evidence_selection_peripheral_device_component = import "peripheral_device.ncl" in
let evidence_selection_process_component = (import "executable-subjects.ncl").process in
let evidence_selection_service_component = import "service.ncl" in
let evidence_selection_session_component = import "session.ncl" in
let evidence_selection_user_component = import "user.ncl" in
let evidence_selection_users_component = import "users.ncl" in
let evidence_selection_startup_item_component = import "startup_item.ncl" in
let evidence_selection_registry_key_component = (import "storage-subjects.ncl")."registry_key" in
let evidence_selection_registry_value_component = (import "storage-subjects.ncl")."registry_value" in
let evidence_selection_prefetch_component = import "prefetch.ncl" in
{
  variant = {
    "field" = "ecspect.target.query.evidence_type",
  } & {cases = c.selected_fields "cases" [
    evidence_selection_admin_group_component,
    evidence_selection_file_component,
    evidence_selection_folder_component,
    evidence_selection_job_component,
    evidence_selection_kernel_component,
    evidence_selection_module_component,
    evidence_selection_network_connection_component,
    evidence_selection_network_interfaces_component,
    evidence_selection_peripheral_device_component,
    evidence_selection_prefetch_component,
    evidence_selection_process_component,
    evidence_selection_registry_key_component,
    evidence_selection_registry_value_component,
    evidence_selection_service_component,
    evidence_selection_session_component,
    evidence_selection_startup_item_component,
    evidence_selection_user_component,
    evidence_selection_users_component,
  ]},
  record_references = c.selected_fields "record_references" [
    evidence_selection_kernel_component,
    evidence_selection_startup_item_component,
    evidence_selection_user_component,
  ],
}

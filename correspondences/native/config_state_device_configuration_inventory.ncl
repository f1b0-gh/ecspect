let author = import "config_state_device_authoring.ncl" in
let donor = import "config_state_count_configuration_inventory.ncl" in
let attachments = import "config_state_device_attachments.ncl" in
author "configuration_inventory" donor attachments

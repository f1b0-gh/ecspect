let author = import "config_state_device_authoring.ncl" in
let donor = import "config_state_count_configuration_assessment.ncl" in
let attachments = import "config_state_device_attachments.ncl" in
author "configuration_assessment" donor attachments

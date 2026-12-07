{
  "event.ecspect.authentication.mfa_used" = { cardinality = "scalar" },
  "event.ecspect.authentication.is_remote" = { cardinality = "scalar" },
  "event.ecspect.authentication.credentials_cleartext" = { cardinality = "scalar" },
  "event.ecspect.authentication.is_new_logon" = { cardinality = "scalar" },

  "event.ecspect.authentication.protocol" = { cardinality = "scalar", allowed_values = ["ntlm", "kerberos", "digest", "openid", "saml", "oauth2", "pap", "chap", "eap", "radius", "basic", "ldap"] },
  "event.ecspect.authentication.protocol_label" = { cardinality = "scalar" },
  "event.ecspect.authentication.unmapped_protocol_code" = { cardinality = "scalar", allowed_values = [0,99] },
  "event.ecspect.authentication.logon_type" = { cardinality = "scalar", allowed_values = ["system", "interactive", "network", "batch", "os_service", "unlock", "network_cleartext", "new_credentials", "remote_interactive", "cached_interactive", "cached_remote_interactive", "cached_unlock"] },
  "event.ecspect.authentication.logon_type_label" = { cardinality = "scalar" },
  "event.ecspect.authentication.unmapped_logon_type_code" = { cardinality = "scalar", allowed_values = [0,99] },
  "event.ecspect.authentication.account_switch_type" = { cardinality = "scalar", allowed_values = ["substitute_user", "impersonate"] },
  "event.ecspect.authentication.account_switch_type_label" = { cardinality = "scalar" },
  "event.ecspect.authentication.unmapped_account_switch_type_code" = { cardinality = "scalar", allowed_values = [0,99] },
}

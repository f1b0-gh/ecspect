[
  {
    operation = "identity_string",
    source_field = "command_uid",
    target_path = "event.ecspect.remediation_command.uid",
    target_object = "objects/extensions/remediation_command_metadata",
    meaning = "The required identifier of the remediation command that pertains to this event. Preserve exact text, including empty strings, leading zeros, case, Unicode and whitespace. This is neither a scan command identifier, process identifier, shell command line nor event identifier. Required source absence and malformed non-text values refuse even when the context already contains a command identifier. Equal existing values are retained and conflicting values refuse atomically. Independent action, classification and unrelated context are preserved. This projection does not certify complete source conversion.",
  },
]

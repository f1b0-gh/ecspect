{
  name = "network_endpoint_assignment",
  instantiated_as = "network",
  roles = ["target"],
  fields = [{
    path = "event.ecspect.network.source_destination_assignment_known",
    type = "boolean",
    description = "Producer assertion about endpoint assignment in this event: true means source and destination identify initiator and responder respectively; false means the assignment is arbitrary and does not assert those roles. Absence makes no assertion. This is not traffic direction relative to a host or perimeter, and must not reorder endpoints or infer client/server. OCSF network_activity.is_src_dst_assignment_known is deprecated since 1.9.0 in favor of initiator_id; preserving this boolean is not a migration to that richer enumeration.",
  }, {
    path = "event.ecspect.network.initiator",
    type = "keyword",
    allowed_values = ["unknown", "source", "destination"],
    description = "Producer-reported initiator relative to the event's unchanged source and destination endpoints. Source identifies the source endpoint as initiator; destination identifies the destination endpoint as initiator, without swapping either endpoint. Unknown is an explicit producer value, distinct from absence. This is not direction relative to a host or perimeter, nor a client/server role inferred from ports. Coexisting assignment certainty must satisfy the selected profile's explicit consistency rules.",
  }, {
    path = "event.ecspect.network.initiator_label",
    type = "keyword",
    description = "Exact producer-supplied initiator label. Known OCSF IDs require their pinned caption when a label is present; Other requires nonblank source-specific text. A label supplied without an ID is preserved without inferring a normalized initiator. No caption is manufactured for an absent label.",
  }, {
    path = "event.ecspect.network.unmapped_initiator_code",
    type = "long",
    description = "Original producer initiator code without a selected normalized endpoint. The OCSF 1.9.0 projection admits Other (99) with its source-specific label, and refuses coexistence with the deprecated certainty boolean because compatibility cannot be established. Unknown (0) is represented explicitly by initiator=unknown, not by this fallback field.",
  }],
}

{
    id = "source_enrichment_observations",
    meaning = "Keep each source enrichment as a distinct occurrence of its attribute name, observed value, and original JSON payload. Preserve producer metadata when present without inferring a native match.",
    records = {
      source_path = ["enrichments"],
      source_object = "enrichment",
      target_collection = "event.ecspect.enrichment_observation",
      untagged_selectors = ["binding"],
      fields = [
        { source = "name", target = "attribute_name" },
        { source = "value", target = "attribute_value" },
        { source = "data", target = "data_json", source_encoding = { kind = "json_value", max_bytes = 65536 } },
        { source = "type", target = "enrichment_type" },
        { source = "provider", target = "enrichment_provider" },
        { source = "short_desc", target = "short_description" },
        { source = "desc", target = "description" },
      ],
      linked_records = [],
    },
  }

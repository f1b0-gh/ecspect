{
    id = "api_request_operation",
    meaning = "Keep the source API request verb on its own API occurrence and preserve any selected event action and previously observed API occurrence.",
    records = {
      source_path = ["api"],
      source_object = "api",
      target_collection = "ecspect.target.api",
      scope = ["source_context", "request"],
      fields = [{ source = "operation", target = "operation" }],
      linked_records = [],
    },
  }

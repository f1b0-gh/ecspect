fun file_declaration => fun process_declaration =>
  let donor = std.array.at 0 file_declaration.fresh_records.records.append in
  let fresh = process_declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" process_declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = (std.record.remove "linked_records" declared_records) & {
        linked_records = declared_records.linked_records @ [{
          source = "file",
          source_record = "file",
          target_collection = "file",
          scope = ["ecspect.context.role", "related_file"],
          binding = "process_file",
          inline_reference = {
            source = "process.ecspect.details.file_ref",
            select_named_target = true,
          },
          fields = donor.fields,
          date_pairs = donor.date_pairs,
          enumerations = donor.enumerations,
          booleans = donor.booleans @ [{source = "is_deleted", target = "ecspect.details.is_deleted"}],
          integers = donor.integers @ [{source = "size", target = "size"}],
          linked_records = donor.linked_records,
        }],
      },
    },
  }

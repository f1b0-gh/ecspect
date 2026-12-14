fun carrier => fun declaration =>
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = declared_records & {
        ancestry = {
          target = "ecspect.ancestors",
          fields = std.array.map (fun member => {source = member.source, target = member.target}) carrier.ancestry_members,
        },
      },
    },
  }

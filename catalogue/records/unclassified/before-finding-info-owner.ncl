
      let fix = import "../../library/logger-legacy-presence-fields.ncl" in
      let embed = import "../../library/logger-embedded-identity.ncl" in
      let base = import "before-reported-logger-values.ncl" in
      (std.record.remove "schema" base) & {
        schema = fix (embed base.schema),
      }
    
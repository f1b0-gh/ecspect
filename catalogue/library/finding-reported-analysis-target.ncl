# Retain a reported target name without selecting a native role by text.
let root = "event.ecspect.anomaly_analysis" in
let leaf = "%{root}.analysis_targets" in
let reported = "reported_name" in
let replace = fun name => fun value => fun original =>
  let rest = if std.record.has_field name original then std.record.remove name original else original in
  std.record.insert name value rest
in
{
  object = fun metadata =>
    let updated = std.array.map (fun field =>
      if field.path == "%{leaf}.binding"
      then replace "allowed_values" (field.allowed_values @ ["reported"]) field
      else field
    ) metadata.fields in
    replace "fields" (updated @ [{path = "%{leaf}.%{reported}", type = "keyword"}]) metadata,
  schema = fun original =>
    let analysis = std.record.get root original.fields in
    let targets = analysis.fields.analysis_targets in
    let tag = targets.variant in
    let name_reference = targets.fields.name_ref in
    let legacy = std.record.map (fun _ prior =>
      let existing_fields = if std.record.has_field "fields" prior then prior.fields else {} in
      let existing_forbidden = if std.record.has_field "forbidden" prior then prior.forbidden else [] in
      prior
      |> replace "fields" (std.record.insert "name_ref" name_reference existing_fields)
      |> replace "forbidden" (existing_forbidden @ [reported])
    ) tag.cases in
    let cases = std.record.insert "reported" {
      fields = {reported_name = {cardinality = "scalar", required = true}},
      forbidden = ["name_ref", "owner_ref"],
    } legacy in
    let updated_fields = replace "name_ref" (replace "required" false name_reference) targets.fields in
    let updated_targets = targets
      |> replace "fields" updated_fields
      |> replace "variant" (replace "cases" cases tag)
    in
    let updated_analysis = replace "fields" (replace "analysis_targets" updated_targets analysis.fields) analysis in
    replace "fields" (replace root updated_analysis original.fields) original,
}

let previous = import "before-reported-details.ncl" in
std.record.remove "fields" previous & {
 fields = std.array.filter (fun field => !std.string.is_match "^ecspect[.]target[.]endpoint_observation[.]reported_details[.]" field.path) previous.fields,
}

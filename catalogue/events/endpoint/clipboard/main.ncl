let definition = (
let previous = (
let previous = (
let previous = (
let base = import "main.before-reported-clipboard.ncl" in
let extend = import "../../../library/reported-clipboard-native-owner.ncl" in
(std.record.remove "schema" base) & {schema = extend base.schema}

) in
let extend = import "../../../library/reported-source-records.ncl" in
extend ["source_process"] previous

) in
let extend = import "../../../library/reported-source-associations.ncl" in
extend ["clipboard"] previous
) in
let model = import "../../../library/security-control-source-decisions.ncl" in
std.record.remove "schema" previous & {schema = model.extend previous.schema}

) in
let admit = import "../../../library/reported-event-severity.ncl" in
admit definition

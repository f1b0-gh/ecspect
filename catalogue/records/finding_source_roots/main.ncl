let body = import "../../library/catalogue/finding-body/main.ncl" in
let select = import "selection.ncl" in
{ record = "finding_source_roots", schema = select body }

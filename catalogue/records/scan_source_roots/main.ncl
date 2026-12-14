let body = import "../../library/catalogue/scan-body/main.ncl" in
let select = import "selection.ncl" in
{ record = "scan_source_roots", schema = select body }

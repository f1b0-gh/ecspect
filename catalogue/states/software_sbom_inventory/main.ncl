let previous = (
let previous = (
(import "../../library/reported-sbom-component-owner.ncl") (import "before-reported-sbom-component-owner.ncl")

) in
let extend = import "../../library/reported-source-details.ncl" in
extend ["product"] previous

) in
let extend = import "../../library/reported-source-records.ncl" in
extend ["sbom"] previous

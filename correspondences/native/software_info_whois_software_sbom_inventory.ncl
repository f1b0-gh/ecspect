# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "software_info_count_software_sbom_inventory.ncl" in
{format_version=1,id="ocsf.software_info.whois.software_sbom_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}

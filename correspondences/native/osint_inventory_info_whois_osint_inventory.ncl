# Native context inherited explicitly; WHOIS fields are shared, not copied.
let context = import "osint_inventory_info_count_osint_inventory.ncl" in
{format_version=1,id="ocsf.osint_inventory_info.whois.osint_inventory",source=context.source,routes=context.routes,rules=[],
fresh_records=import "../library/whois-records.ncl"}

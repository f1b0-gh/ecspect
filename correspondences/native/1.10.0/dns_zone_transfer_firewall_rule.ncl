let base = (import "dns-zone-route.ncl") "firewall_rule" [] [] in
base & {fresh_records = import "../../library/firewall-rule-records.ncl"}

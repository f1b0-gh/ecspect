let base = (import "dns-zone-route.ncl") "peers" [] [] in
base & {peer_records = (import "dns_activity_peer_endpoints.ncl").peer_records}

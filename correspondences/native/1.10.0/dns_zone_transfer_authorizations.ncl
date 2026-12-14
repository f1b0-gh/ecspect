let base = (import "dns-zone-route.ncl") "authorizations" [] [] in
base & {fresh_records = (import "account_change_authorizations.ncl").fresh_records}

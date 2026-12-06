let prior = import "before-finding-info-owner.ncl" in
let identity = (import "../../../library/required-finding-info-owner-v5.ncl") prior in
(import "../../../library/finding-info-alternate-uid.ncl").owner identity

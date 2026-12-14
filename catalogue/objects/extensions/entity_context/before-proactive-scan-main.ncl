let base = import "before-proxy-main.ncl" in
let proxy = import "../../../library/proxy-native-candidate.ncl" in
proxy.extend_entity_context base

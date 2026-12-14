let original = (import "../../_experiment_fragments/experiment_node_42363.ncl") in
let owner = import "../../library/catalogue/discovery-bodies/osint_inventory/indicators.ncl" in
original & {
  fields = {
    "ecspect.target.indicator_malware_link" = owner.fields."ecspect.target.indicator_malware_link",
  },
  record_links = {
    "ecspect.target.indicator_malware_link" = owner.record_links."ecspect.target.indicator_malware_link",
  },
}

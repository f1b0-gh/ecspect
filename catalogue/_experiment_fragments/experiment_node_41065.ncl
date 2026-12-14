let ecspect_shared_0 = {"fields"={"entity"={"fields"={"id"={"cardinality"="scalar","min_length"=0}}}}} in
let ecspect_shared_1 = {"fields"={"entity"={"fields"={"id"={"cardinality"="scalar","min_length"=1}}}}} in
{"fields"={"event.ecspect.finding_context.source_family"={"cardinality"="scalar",},},"variant"={"field"="event.ecspect.finding_context.source_family","required"=false,"untagged"=ecspect_shared_1,"cases"={"incident"=ecspect_shared_1,"primary"=ecspect_shared_0,"legacy"=ecspect_shared_0,},},}

(((
({"format_version"=1,"fields"={"@timestamp"={"cardinality"="scalar","required"=true,},"event.dataset"={"cardinality"="scalar","required"=true,"min_length"=1,},"event.action"={},"event.category"={},"event.type"={},"event.outcome"={},"event.original"={},"ecspect.normalization.unmapped"=(import "../../_experiment_fragments/experiment_node_42167.ncl"),"event.start"={"cardinality"="scalar"},"event.end"={"cardinality"="scalar"},"event.duration"={"cardinality"="scalar"},"event.timezone"={},"event.id"={},},}) & {fields = import "../../library/original-event-size-fields.ncl"}
) & (import "../../library/original-event-unmapped.ncl")
) & {fields=import "../../library/event-aggregation-count-fields.ncl"}
) & {fields=import "../../library/event-result-fields.ncl"}

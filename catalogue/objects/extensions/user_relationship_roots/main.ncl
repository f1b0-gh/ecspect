let before = import "before-reported-target-user-main.ncl" in
let layout = import "../../../library/reported-target-user-layout.ncl" in
layout.extend_relationship_object before

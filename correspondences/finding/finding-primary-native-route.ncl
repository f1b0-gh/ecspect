fun route => if route.target.kind == "record" then
  route & { target.definition | force = "records/unclassified_finding" }
else route

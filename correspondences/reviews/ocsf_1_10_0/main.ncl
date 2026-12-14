{
  version = "1.10.0",
  attributes =
    (import "classes.ncl") @ (import "objects.ncl") @ (import "risk.ncl"),
  historical = import "historical.ncl",
}

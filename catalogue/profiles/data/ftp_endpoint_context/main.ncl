{
  "name" = "ftp_endpoint_context",
  "classes" = ["content"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "data",
  },
  "schema" = {
    "format_version" = 1,
    "fields" = {
      "event.ecspect.ja4_fingerprints" = import "../../../library/ja4-fingerprints.ncl",
      "source" = {
        "fields" = {
          "ip" = {},
        },
      },
      "destination" = {
        "fields" = {
          "ip" = {},
        },
      },
    },
    "any_of" = [
      ["source"],
      ["destination"],
    ],
  },
}

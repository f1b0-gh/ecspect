# Unknown activity retains contextual notes and checked source-owner links.
let component = import "../../library/catalogue/finding-body/findings/notes.ncl" in
let notes = component.fields."event.ecspect.note_observation" in
{ fields = { "event.ecspect.note_observation" =
  (std.record.remove "variant" notes) & {
    variant = {
      field = "identity_binding",
      required = true,
      cases = {
        contextual_note = { forbidden = ["native_note_ref", "uid_ref"] },
      },
    },
  }
}, record_references = {
  note_owner_source_user = component.record_references.note_owner_source_user,
} }

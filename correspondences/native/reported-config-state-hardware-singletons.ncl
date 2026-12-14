# Keep the source's display and keyboard observations distinct under the same
# primary host. Retain exact integer_t values, including the decimal fallback.
let text = fun member leaf => { source = member, target = leaf } in
let integer = fun member leaf => {
  source = member,
  target = leaf,
  decimal = { target = "%{leaf}_decimal", max_bytes = 32766 },
} in
[
  {
    source_collection = "desktop_display",
    source_record = "display",
    target_collection = "desktop_display",
    scalar = true,
    fields = [],
    integers = [
      integer "color_depth" "color_depth",
      integer "physical_height" "physical_height",
      integer "physical_orientation" "physical_orientation",
      integer "physical_width" "physical_width",
      integer "scale_factor" "scale_factor",
    ],
    children = [],
    linked_records = [],
  },
  {
    source_collection = "keyboard_info",
    source_record = "keyboard_info",
    target_collection = "keyboard",
    scalar = true,
    fields = [
      text "ime" "ime_file_name",
      text "keyboard_layout" "layout",
      text "keyboard_type" "keyboard_type",
    ],
    integers = [
      integer "function_keys" "function_key_count",
      integer "keyboard_subtype" "subtype",
    ],
    children = [],
    linked_records = [],
  },
]

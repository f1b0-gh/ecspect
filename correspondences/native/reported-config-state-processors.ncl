# The Config State hardware observation owns both ordered arrays. Each input
# entry creates its own occurrence, including equal and empty entries.
let architecture = import "reported-processor-architecture.ncl" in
let integer = fun member leaf => {
  source = member,
  target = leaf,
  decimal = { target = "%{leaf}_decimal", max_bytes = 32766 },
} in
let pair = fun member native values => {
  source = "%{member}_id",
  source_label = member,
  target = native,
  target_label = "%{native}_label",
  target_unmapped = "unmapped_%{native}_code",
  require_other_label = true,
  known_values = std.array.map_with_index (fun index value =>
    { source_id = index + 1, target_value = value }) values,
} in
[
  {
    source_collection = "cpu_info_list",
    source_record = "cpu_info",
    target_collection = "processors",
    fields = [],
    integers = [
      integer "cores" "core_count",
      integer "cpu_bits" "address_bits",
      integer "speed_mhz" "nominal_speed_mhz",
    ],
    enumerations = [
      architecture "architecture" "architecture_label" "unmapped_architecture_code",
    ],
    children = [],
    linked_records = [],
  },
  {
    source_collection = "gpu_info_list",
    source_record = "gpu_info",
    target_collection = "graphics_processors",
    fields = [],
    integers = [
      integer "cores" "core_count",
      integer "vram_size" "vram_size",
    ],
    enumerations = [
      pair "bus_type" "bus_type" [
        "onboard", "pcie_x16", "pcie_x8", "mxm_type_a", "mxm_type_b", "m2", "cxl",
      ],
      pair "vram_mode" "vram_mode" ["shared", "dedicated"],
    ],
    children = [],
    linked_records = [],
  },
]

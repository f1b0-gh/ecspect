# Retain reported hardware scalars on the Config State Device's primary
# observation. Keep total and legacy processor fields separate, with no unit
# conversion for megabytes or MHz.
let text = fun from_leaf to_leaf => {source = from_leaf, target = to_leaf} in
let integer = fun from_leaf to_leaf => {
  source = from_leaf,
  target = to_leaf,
  decimal = {target = "%{to_leaf}_decimal", max_bytes = 32766},
} in
{
  architecture = (import "reported-processor-architecture.ncl")
    "processor_architecture" "processor_architecture_label" "unmapped_processor_architecture_code",
  uuid_reference = true,
  processor_carriers = true,
  children = (import "reported-config-state-hardware-singletons.ncl") @ (import "reported-config-state-processors.ncl"),
  fields = [
    text "bios_date" "bios_date",
    text "bios_manufacturer" "bios_manufacturer",
    text "bios_ver" "bios_version",
    text "chassis" "chassis",
    text "cpu_type" "legacy_processor_type",
  ],
  integers = [
    integer "cores" "core_count",
    integer "cpu_bits" "legacy_address_bits",
    integer "cpu_cores" "legacy_core_count",
    integer "cpu_count" "processor_count",
    integer "cpu_speed" "legacy_speed_mhz",
    integer "gpu_count" "graphics_processor_count",
    integer "ram_size" "ram_size_mb",
  ],
}

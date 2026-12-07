//! Typed hardware and exact numeric alternatives on one peer occurrence.
use super::super::source_presence;
use super::{Error, RawNode, Refusal, ValidationPlan, Value, invalid, reported_details};
use crate::validation::LinkedRecordValue;

const POSITIONS: &[(&str, &str)] = &[
    ("hw_info", "hw_info"),
    ("hw_info.bios_date", "hw_info.bios_date"),
    ("hw_info.bios_manufacturer", "hw_info.bios_manufacturer"),
    ("hw_info.bios_ver", "hw_info.bios_ver"),
    ("hw_info.chassis", "hw_info.chassis"),
    ("hw_info.cores", "hw_info.cores"),
    ("hw_info.cores", "hw_info.cores_decimal"),
    ("hw_info.cpu_architecture", "hw_info.cpu_architecture"),
    ("hw_info.cpu_architecture_id", "hw_info.cpu_architecture_id"),
    ("hw_info.cpu_bits", "hw_info.cpu_bits"),
    ("hw_info.cpu_bits", "hw_info.cpu_bits_decimal"),
    ("hw_info.cpu_cores", "hw_info.cpu_cores"),
    ("hw_info.cpu_cores", "hw_info.cpu_cores_decimal"),
    ("hw_info.cpu_count", "hw_info.cpu_count"),
    ("hw_info.cpu_count", "hw_info.cpu_count_decimal"),
    ("hw_info.cpu_info_list", "hw_info.cpu_info_list"),
    (
        "hw_info.cpu_info_list[].cores",
        "hw_info.cpu_info_list.cores",
    ),
    (
        "hw_info.cpu_info_list[].cores",
        "hw_info.cpu_info_list.cores_decimal",
    ),
    (
        "hw_info.cpu_info_list[].cpu_architecture",
        "hw_info.cpu_info_list.cpu_architecture",
    ),
    (
        "hw_info.cpu_info_list[].cpu_architecture_id",
        "hw_info.cpu_info_list.cpu_architecture_id",
    ),
    (
        "hw_info.cpu_info_list[].cpu_bits",
        "hw_info.cpu_info_list.cpu_bits",
    ),
    (
        "hw_info.cpu_info_list[].cpu_bits",
        "hw_info.cpu_info_list.cpu_bits_decimal",
    ),
    (
        "hw_info.cpu_info_list[].model",
        "hw_info.cpu_info_list.model",
    ),
    (
        "hw_info.cpu_info_list[].speed_mhz",
        "hw_info.cpu_info_list.speed_mhz",
    ),
    (
        "hw_info.cpu_info_list[].speed_mhz",
        "hw_info.cpu_info_list.speed_mhz_decimal",
    ),
    (
        "hw_info.cpu_info_list[].vendor_name",
        "hw_info.cpu_info_list.vendor_name",
    ),
    ("hw_info.cpu_speed", "hw_info.cpu_speed"),
    ("hw_info.cpu_speed", "hw_info.cpu_speed_decimal"),
    ("hw_info.cpu_type", "hw_info.cpu_type"),
    ("hw_info.desktop_display", "hw_info.desktop_display"),
    (
        "hw_info.desktop_display.color_depth",
        "hw_info.desktop_display.color_depth",
    ),
    (
        "hw_info.desktop_display.color_depth",
        "hw_info.desktop_display.color_depth_decimal",
    ),
    (
        "hw_info.desktop_display.physical_height",
        "hw_info.desktop_display.physical_height",
    ),
    (
        "hw_info.desktop_display.physical_height",
        "hw_info.desktop_display.physical_height_decimal",
    ),
    (
        "hw_info.desktop_display.physical_orientation",
        "hw_info.desktop_display.physical_orientation",
    ),
    (
        "hw_info.desktop_display.physical_orientation",
        "hw_info.desktop_display.physical_orientation_decimal",
    ),
    (
        "hw_info.desktop_display.physical_width",
        "hw_info.desktop_display.physical_width",
    ),
    (
        "hw_info.desktop_display.physical_width",
        "hw_info.desktop_display.physical_width_decimal",
    ),
    (
        "hw_info.desktop_display.scale_factor",
        "hw_info.desktop_display.scale_factor",
    ),
    (
        "hw_info.desktop_display.scale_factor",
        "hw_info.desktop_display.scale_factor_decimal",
    ),
    ("hw_info.gpu_count", "hw_info.gpu_count"),
    ("hw_info.gpu_count", "hw_info.gpu_count_decimal"),
    ("hw_info.gpu_info_list", "hw_info.gpu_info_list"),
    (
        "hw_info.gpu_info_list[].bus_type",
        "hw_info.gpu_info_list.bus_type",
    ),
    (
        "hw_info.gpu_info_list[].bus_type_id",
        "hw_info.gpu_info_list.bus_type_id",
    ),
    (
        "hw_info.gpu_info_list[].cores",
        "hw_info.gpu_info_list.cores",
    ),
    (
        "hw_info.gpu_info_list[].cores",
        "hw_info.gpu_info_list.cores_decimal",
    ),
    (
        "hw_info.gpu_info_list[].model",
        "hw_info.gpu_info_list.model",
    ),
    (
        "hw_info.gpu_info_list[].vendor_name",
        "hw_info.gpu_info_list.vendor_name",
    ),
    (
        "hw_info.gpu_info_list[].vram_mode",
        "hw_info.gpu_info_list.vram_mode",
    ),
    (
        "hw_info.gpu_info_list[].vram_mode_id",
        "hw_info.gpu_info_list.vram_mode_id",
    ),
    (
        "hw_info.gpu_info_list[].vram_size",
        "hw_info.gpu_info_list.vram_size",
    ),
    (
        "hw_info.gpu_info_list[].vram_size",
        "hw_info.gpu_info_list.vram_size_decimal",
    ),
    ("hw_info.keyboard_info", "hw_info.keyboard_info"),
    (
        "hw_info.keyboard_info.function_keys",
        "hw_info.keyboard_info.function_keys",
    ),
    (
        "hw_info.keyboard_info.function_keys",
        "hw_info.keyboard_info.function_keys_decimal",
    ),
    ("hw_info.keyboard_info.ime", "hw_info.keyboard_info.ime"),
    (
        "hw_info.keyboard_info.keyboard_layout",
        "hw_info.keyboard_info.keyboard_layout",
    ),
    (
        "hw_info.keyboard_info.keyboard_subtype",
        "hw_info.keyboard_info.keyboard_subtype",
    ),
    (
        "hw_info.keyboard_info.keyboard_subtype",
        "hw_info.keyboard_info.keyboard_subtype_decimal",
    ),
    (
        "hw_info.keyboard_info.keyboard_type",
        "hw_info.keyboard_info.keyboard_type",
    ),
    ("hw_info.ram_size", "hw_info.ram_size"),
    ("hw_info.ram_size", "hw_info.ram_size_decimal"),
    ("hw_info.serial_number", "hw_info.serial_number"),
    ("hw_info.uuid", "hw_info.uuid"),
    ("hw_info.vendor_name", "hw_info.vendor_name"),
];
const DECIMAL: LinkedRecordValue<'static> = LinkedRecordValue::IntegerDecimal {
    max_bytes: reported_details::MAX_DECIMAL_BYTES,
};
const CPU_INFO: &[(&str, LinkedRecordValue<'static>)] = &[
    ("cores", LinkedRecordValue::Integer),
    ("cores_decimal", DECIMAL),
    ("cpu_architecture", LinkedRecordValue::Text),
    ("cpu_architecture_id", LinkedRecordValue::Integer),
    ("cpu_bits", LinkedRecordValue::Integer),
    ("cpu_bits_decimal", DECIMAL),
    ("model", LinkedRecordValue::Text),
    ("speed_mhz", LinkedRecordValue::Integer),
    ("speed_mhz_decimal", DECIMAL),
    ("vendor_name", LinkedRecordValue::Text),
];
const GPU_INFO: &[(&str, LinkedRecordValue<'static>)] = &[
    ("bus_type", LinkedRecordValue::Text),
    ("bus_type_id", LinkedRecordValue::Integer),
    ("cores", LinkedRecordValue::Integer),
    ("cores_decimal", DECIMAL),
    ("model", LinkedRecordValue::Text),
    ("vendor_name", LinkedRecordValue::Text),
    ("vram_mode", LinkedRecordValue::Text),
    ("vram_mode_id", LinkedRecordValue::Integer),
    ("vram_size", LinkedRecordValue::Integer),
    ("vram_size_decimal", DECIMAL),
];
const DOMAINS: &[(&str, LinkedRecordValue<'static>)] = &[
    ("hw_info.bios_date", LinkedRecordValue::Text),
    ("hw_info.bios_manufacturer", LinkedRecordValue::Text),
    ("hw_info.bios_ver", LinkedRecordValue::Text),
    ("hw_info.chassis", LinkedRecordValue::Text),
    ("hw_info.cores", LinkedRecordValue::Integer),
    ("hw_info.cores_decimal", DECIMAL),
    ("hw_info.cpu_architecture", LinkedRecordValue::Text),
    ("hw_info.cpu_architecture_id", LinkedRecordValue::Integer),
    ("hw_info.cpu_bits", LinkedRecordValue::Integer),
    ("hw_info.cpu_bits_decimal", DECIMAL),
    ("hw_info.cpu_cores", LinkedRecordValue::Integer),
    ("hw_info.cpu_cores_decimal", DECIMAL),
    ("hw_info.cpu_count", LinkedRecordValue::Integer),
    ("hw_info.cpu_count_decimal", DECIMAL),
    ("hw_info.cpu_speed", LinkedRecordValue::Integer),
    ("hw_info.cpu_speed_decimal", DECIMAL),
    ("hw_info.cpu_type", LinkedRecordValue::Text),
    (
        "hw_info.desktop_display.color_depth",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.desktop_display.color_depth_decimal", DECIMAL),
    (
        "hw_info.desktop_display.physical_height",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.desktop_display.physical_height_decimal", DECIMAL),
    (
        "hw_info.desktop_display.physical_orientation",
        LinkedRecordValue::Integer,
    ),
    (
        "hw_info.desktop_display.physical_orientation_decimal",
        DECIMAL,
    ),
    (
        "hw_info.desktop_display.physical_width",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.desktop_display.physical_width_decimal", DECIMAL),
    (
        "hw_info.desktop_display.scale_factor",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.desktop_display.scale_factor_decimal", DECIMAL),
    ("hw_info.gpu_count", LinkedRecordValue::Integer),
    ("hw_info.gpu_count_decimal", DECIMAL),
    (
        "hw_info.keyboard_info.function_keys",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.keyboard_info.function_keys_decimal", DECIMAL),
    ("hw_info.keyboard_info.ime", LinkedRecordValue::Text),
    (
        "hw_info.keyboard_info.keyboard_layout",
        LinkedRecordValue::Text,
    ),
    (
        "hw_info.keyboard_info.keyboard_subtype",
        LinkedRecordValue::Integer,
    ),
    ("hw_info.keyboard_info.keyboard_subtype_decimal", DECIMAL),
    (
        "hw_info.keyboard_info.keyboard_type",
        LinkedRecordValue::Text,
    ),
    ("hw_info.ram_size", LinkedRecordValue::Integer),
    ("hw_info.ram_size_decimal", DECIMAL),
    ("hw_info.serial_number", LinkedRecordValue::Text),
    ("hw_info.uuid", LinkedRecordValue::Text),
    ("hw_info.vendor_name", LinkedRecordValue::Text),
    (
        "hw_info.cpu_info_list",
        LinkedRecordValue::ObjectArray(CPU_INFO),
    ),
    (
        "hw_info.gpu_info_list",
        LinkedRecordValue::ObjectArray(GPU_INFO),
    ),
];

pub(super) fn placements() -> impl Iterator<Item = (&'static str, &'static str)> {
    POSITIONS.iter().copied()
}

pub(super) struct Plan(source_presence::Plan);

impl Plan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let attr = &reference["objects"]["network_endpoint"]["attributes"]["hw_info"];
        if attr["object_type"] != "device_hw_info"
            || attr["type"] != "object_t"
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        {
            return Err(invalid("reported peer hardware source authority differs"));
        }
        Ok(Self(source_presence::Plan::compile_projection(
            reference,
            "device_hw_info",
            &[],
        )?))
    }

    pub(super) fn collect(
        &self,
        source: RawNode<'_>,
        output: &mut reported_details::Report,
    ) -> Result<(), Refusal> {
        self.0.validate(source).map_err(|_| Refusal::SourceValue)?;
        let value =
            reported_details::typed_object(source, "hw_info", &mut output.nested_pairs, &[])?;
        output.values.insert("hw_info".into(), value);
        Ok(())
    }
}

pub(super) fn validate_native(
    native: &ValidationPlan,
    selectors: &[(&str, Option<&str>)],
) -> Result<(), Error> {
    if DOMAINS.iter().any(|(path, domain)| {
        !native.linked_record_value(
            super::POOL,
            &format!("{}.{path}", reported_details::OWNER),
            selectors,
            *domain,
        )
    }) {
        return Err(invalid(
            "reported peer hardware needs typed native authority",
        ));
    }
    Ok(())
}

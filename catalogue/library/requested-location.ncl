let ecspect_shared_0 = {"kind"="source_ancestor_reference","depth"=2,"field"="native_owner_ref","target_field"="geo"} in
let ecspect_shared_1 = {"fields"={"native_owner_ref"={"required"=true,"cardinality"="scalar","min_length"=1},"native_geo_ref"={"required"=true,"cardinality"="scalar","min_length"=1}}} in
let ecspect_shared_2 = {"cardinality"="scalar","min_length"=1} in
let ecspect_shared_3 = {"root"="threat.enrichments","descend"=[{"field"="indicator"},{"field"="geo"}]} in
let ecspect_shared_4 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="geodetic_vertical_accuracy"}] in
let ecspect_shared_5 = [{"field"="geo"},{"field"="ecspect.partial_coordinates"},{"field"="longitude"}] in
let ecspect_shared_6 = [{"field"="geo"},{"field"="ecspect.partial_coordinates"},{"field"="latitude"}] in
let ecspect_shared_7 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="horizontal_accuracy"}] in
let ecspect_shared_8 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="geodetic_altitude"}] in
let ecspect_shared_9 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="pressure_altitude"}] in
let ecspect_shared_10 = {"root"="threat.indicator","descend"=[{"field"="geo"}]} in
let ecspect_shared_11 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="is_on_premises"}] in
let ecspect_shared_12 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="isp_name"}] in
let ecspect_shared_13 = [{"field"="geo"},{"field"="ecspect.context"},{"field"="provider"}] in
let ecspect_shared_14 = {"cardinality"="scalar","min_length"=0} in
let ecspect_shared_15 = {"root"="destination","descend"=[{"field"="geo"}]} in
let ecspect_shared_16 = {"root"="host.target","descend"=[{"field"="geo"}]} in
let ecspect_shared_17 = {"field"="location","variant"="enrichment_indicator"} in
let ecspect_shared_18 = {"root"="source","descend"=[{"field"="geo"}]} in
let ecspect_shared_19 = {"root"="host","descend"=[{"field"="geo"}]} in
let ecspect_shared_20 = {"field"="location","variant"="primary_indicator"} in
let ecspect_shared_21 = {"field"="location","variant"="primary_host"} in
let ecspect_shared_22 = {"field"="location","variant"="destination"} in
let ecspect_shared_23 = {"field"="location","variant"="target_host"} in
let ecspect_shared_24 = {"field"="location","variant"="observer"} in
let ecspect_shared_25 = {"field"="location","variant"="client"} in
let ecspect_shared_26 = {"field"="location","variant"="server"} in
let ecspect_shared_27 = {"field"="location","variant"="source"} in
let ecspect_shared_28 = {"cardinality"="scalar","min_length"=0,"lexical"="json_number"} in
let ecspect_shared_29 = [{"field"="geo"},{"field"="country_iso_code"}] in
let ecspect_shared_30 = [{"field"="geo"},{"field"="region_iso_code"}] in
let ecspect_shared_31 = [{"field"="geo"},{"field"="continent_name"}] in
let ecspect_shared_32 = [{"field"="geo"},{"field"="postal_code"}] in
let ecspect_shared_33 = [{"field"="geo"},{"field"="city_name"}] in
let ecspect_shared_34 = [{"field"="geo"},{"field"="name"}] in
let ecspect_shared_35 = [{"field"="ecspect.context"},{"field"="geodetic_vertical_accuracy"}] in
let ecspect_shared_36 = [{"field"="ecspect.partial_coordinates"},{"field"="longitude"}] in
let ecspect_shared_37 = [{"field"="ecspect.partial_coordinates"},{"field"="latitude"}] in
let ecspect_shared_38 = [{"field"="ecspect.context"},{"field"="horizontal_accuracy"}] in
let ecspect_shared_39 = [{"field"="ecspect.context"},{"field"="geodetic_altitude"}] in
let ecspect_shared_40 = [{"field"="ecspect.context"},{"field"="pressure_altitude"}] in
let ecspect_shared_41 = [{"field"="ecspect.context"},{"field"="is_on_premises"}] in
let ecspect_shared_42 = [{"field"="ecspect.context"},{"field"="isp_name"}] in
let ecspect_shared_43 = [{"field"="ecspect.context"},{"field"="provider"}] in
# Complete source location for an independently intended placement association.
# Native routes and selected-point predicates are fixed here; callers supply only source geometry.
let c = import "composition.ncl" in
let reference_templates = {
  "owner_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = [],
    },
  },
  "geo_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_primary_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_21, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_19,
    "within" = ecspect_shared_0,
  },
  "owner_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "host.target",
      "descend" = [],
    },
  },
  "geo_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_target_host" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_23, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_16,
    "within" = ecspect_shared_0,
  },
  "owner_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "observer",
      "descend" = [],
    },
  },
  "geo_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_observer" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_24, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "observer.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "owner_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "source",
      "descend" = [],
    },
  },
  "geo_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_source" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_27, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_18,
    "within" = ecspect_shared_0,
  },
  "owner_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "destination",
      "descend" = [],
    },
  },
  "geo_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_destination" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_22, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_15,
    "within" = ecspect_shared_0,
  },
  "owner_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "client",
      "descend" = [],
    },
  },
  "geo_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_client" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_25, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "client.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "owner_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "server",
      "descend" = [],
    },
  },
  "geo_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_server" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_26, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = {
      "root" = "server.geo",
      "descend" = [],
    },
    "within" = ecspect_shared_0,
  },
  "owner_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "threat.indicator",
      "descend" = [],
    },
  },
  "geo_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_primary_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_20, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_10,
    "within" = ecspect_shared_0,
  },
  "owner_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "native_owner_ref",
      }],
    },
    "target" = {
      "root" = "threat.enrichments",
      "descend" = [{
        "field" = "indicator",
      }],
    },
  },
  "geo_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "native_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
  },
  "coordinates_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "coordinates_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
    "target_geo_point" = "coordinates_2",
  },
  "lat_long_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "lat_long_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "geohash_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "geohash_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
    "target_geo_point" = "geohash",
  },
  "latitude_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "longitude_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
    "target_geo_point" = "numeric_point",
  },
  "partial_latitude_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "partial_latitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
  },
  "partial_longitude_geo_ref_enrichment_indicator" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, ecspect_shared_17, {
        "field" = "partial_longitude_geo_ref",
      }],
    },
    "target" = ecspect_shared_3,
    "within" = ecspect_shared_0,
  },
  "city_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "city_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_33,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_33,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "city_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_33,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_33,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "city_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "city_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_33,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "city_name",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "city_name",
    },
  },
  "continent_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "continent_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_31,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "continent_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "continent_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "continent_name",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_31,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "continent_name",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "continent_name",
    },
  },
  "country_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "country_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_29,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "country_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "country_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "country_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_29,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "country_iso_code",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "country_iso_code",
    },
  },
  "postal_code_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "postal_code_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_32,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "postal_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "postal_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "postal_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_32,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "postal_code",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "postal_code",
    },
  },
  "region_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "region_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_30,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_30,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "region_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_30,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_30,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "region_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "region_iso_code",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_30,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "region_iso_code",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "region_iso_code",
    },
  },
  "name_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "name_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_34,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_34,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_34,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_34,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = [{
          "field" = "name",
        }],
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_34,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "name",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "name",
    },
  },
  "provider_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "provider_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_13,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_13,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_43,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_13,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_13,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_43,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_43,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_13,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "provider",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.provider",
    },
  },
  "is_on_premises_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "is_on_premises_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_11,
      "value_type" = "boolean",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_11,
        "value_type" = "boolean",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_41,
        "value_type" = "boolean",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_11,
        "value_type" = "boolean",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_11,
        "value_type" = "boolean",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_41,
        "value_type" = "boolean",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_41,
        "value_type" = "boolean",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_11,
        "value_type" = "boolean",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "is_on_premises",
        }],
        "value_type" = "boolean",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.is_on_premises",
    },
  },
  "isp_name_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "isp_name_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_12,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_12,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_12,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_12,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_42,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_12,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "isp_name",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.isp_name",
    },
  },
  "geodetic_altitude_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "geodetic_altitude_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_8,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_39,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_8,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "geodetic_altitude",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.geodetic_altitude",
    },
  },
  "pressure_altitude_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "pressure_altitude_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_9,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_40,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_40,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_40,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_9,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "pressure_altitude",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.pressure_altitude",
    },
  },
  "geodetic_vertical_accuracy_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "geodetic_vertical_accuracy_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_4,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_4,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_35,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_4,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_4,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_35,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_35,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_4,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "geodetic_vertical_accuracy",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.geodetic_vertical_accuracy",
    },
  },
  "horizontal_accuracy_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "horizontal_accuracy_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_7,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_38,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_7,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.context",
        }, {
          "field" = "horizontal_accuracy",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "native_geo_ref",
      "target_field" = "ecspect.context.horizontal_accuracy",
    },
  },
  "latitude_partial_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "latitude_partial_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_6,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_37,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_6,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.partial_coordinates",
        }, {
          "field" = "latitude",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "partial_latitude_geo_ref",
      "target_field" = "ecspect.partial_coordinates.latitude",
    },
  },
  "longitude_partial_ref" = {
    "source" = {
      "root" = "event.ecspect.managed_entity.updated",
      "descend" = [{
        "field" = "desired_device",
      }, {
        "field" = "location",
      }, {
        "field" = "longitude_partial_ref",
      }],
    },
    "target" = {
      "root" = "host",
      "descend" = ecspect_shared_5,
      "value_type" = "string",
      "alternatives" = [{
        "root" = "host.target",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      }, {
        "root" = "observer.geo",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
      }, {
        "root" = "source",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      }, {
        "root" = "destination",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      }, {
        "root" = "client.geo",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
      }, {
        "root" = "server.geo",
        "descend" = ecspect_shared_36,
        "value_type" = "string",
      }, {
        "root" = "threat.indicator",
        "descend" = ecspect_shared_5,
        "value_type" = "string",
      }, {
        "root" = "threat.enrichments",
        "descend" = [{
          "field" = "indicator",
        }, {
          "field" = "geo",
        }, {
          "field" = "ecspect.partial_coordinates",
        }, {
          "field" = "longitude",
        }],
        "value_type" = "string",
      }],
    },
    "within" = {
      "kind" = "source_ancestor_reference",
      "depth" = 2,
      "field" = "partial_longitude_geo_ref",
      "target_field" = "ecspect.partial_coordinates.longitude",
    },
  },
} in
{
  body = {
    "cardinality" = "scalar",
    "fields" = {
      "relation" = {
        "cardinality" = "scalar",
        "min_length" = 0,
        "required" = true,
        "allowed_values" = ["requested_placement"],
      },
      "native_owner_kind" = {
        "cardinality" = "scalar",
        "min_length" = 1,
        "allowed_values" = ["primary_host", "target_host", "observer", "source", "destination", "client", "server", "primary_indicator", "enrichment_indicator"],
      },
      "native_owner_ref" = ecspect_shared_2,
      "native_geo_ref" = ecspect_shared_2,
      "description" = ecspect_shared_14,
      "name_ref" = ecspect_shared_2,
      "desired_city" = ecspect_shared_14,
      "city_ref" = ecspect_shared_2,
      "desired_continent" = ecspect_shared_14,
      "continent_ref" = ecspect_shared_2,
      "desired_country" = ecspect_shared_14,
      "country_ref" = ecspect_shared_2,
      "desired_postal_code" = ecspect_shared_14,
      "postal_code_ref" = ecspect_shared_2,
      "desired_region" = ecspect_shared_14,
      "region_ref" = ecspect_shared_2,
      "provider_ref" = ecspect_shared_2,
      "is_on_premises" = {
        "cardinality" = "scalar",
      },
      "is_on_premises_ref" = ecspect_shared_2,
      "isp_name" = ecspect_shared_14,
      "isp_name_ref" = ecspect_shared_2,
      "geodetic_altitude" = ecspect_shared_14,
      "geodetic_altitude_ref" = ecspect_shared_2,
      "pressure_altitude" = ecspect_shared_14,
      "pressure_altitude_ref" = ecspect_shared_2,
      "geodetic_vertical_accuracy" = ecspect_shared_14,
      "geodetic_vertical_accuracy_ref" = ecspect_shared_2,
      "horizontal_accuracy" = ecspect_shared_14,
      "horizontal_accuracy_ref" = ecspect_shared_2,
      "desired_coordinates" = {
        "cardinality" = "array",
        "min_length" = 0,
        "lexical" = "json_number",
        "min_items" = 2,
        "max_items" = 2,
      },
      "desired_latitude" = ecspect_shared_28,
      "desired_longitude" = ecspect_shared_28,
      "desired_geohash" = ecspect_shared_14,
      "coordinates_geo_ref" = ecspect_shared_2,
      "lat_long_geo_ref" = ecspect_shared_2,
      "geohash_geo_ref" = ecspect_shared_2,
      "partial_latitude_geo_ref" = ecspect_shared_2,
      "partial_longitude_geo_ref" = ecspect_shared_2,
      "latitude_geo_ref" = ecspect_shared_2,
      "longitude_geo_ref" = ecspect_shared_2,
      "latitude_partial_ref" = ecspect_shared_2,
      "longitude_partial_ref" = ecspect_shared_2,
      "partial_coordinates" = {
        "cardinality" = "scalar",
        "fields" = {
          "latitude" = ecspect_shared_28,
          "longitude" = ecspect_shared_28,
        },
        "one_of" = [["latitude"], ["longitude"]],
      },
      "location_provider" = ecspect_shared_14,
    },
    "any_of" = [["desired_city"], ["city_ref"], ["desired_country"], ["country_ref"], ["desired_postal_code"], ["postal_code_ref"], ["desired_region"], ["region_ref"]],
    "dependent_any_of" = {
      "city_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "continent_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "country_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "postal_code_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "region_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "name_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "provider_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "is_on_premises_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "isp_name_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "geodetic_altitude_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "pressure_altitude_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "geodetic_vertical_accuracy_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "horizontal_accuracy_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "coordinates_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "lat_long_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "geohash_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "latitude_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "longitude_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref"]],
      "partial_latitude_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref", "latitude_partial_ref"]],
      "partial_longitude_geo_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref", "longitude_partial_ref"]],
      "latitude_partial_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref", "partial_latitude_geo_ref"]],
      "longitude_partial_ref" = [["native_owner_kind", "native_owner_ref", "native_geo_ref", "partial_longitude_geo_ref"]],
      "native_owner_kind" = [["native_owner_ref", "native_geo_ref"]],
      "native_owner_ref" = [["native_owner_kind", "native_geo_ref"]],
      "native_geo_ref" = [["native_owner_kind", "native_owner_ref"]],
      "desired_latitude" = [["desired_longitude"], ["longitude_geo_ref"], ["longitude_partial_ref"]],
      "desired_longitude" = [["desired_latitude"], ["latitude_geo_ref"], ["latitude_partial_ref"]],
    },
    "not_together" = [["city_ref", "desired_city"], ["continent_ref", "desired_continent"], ["country_ref", "desired_country"], ["desired_postal_code", "postal_code_ref"], ["desired_region", "region_ref"], ["description", "name_ref"], ["location_provider", "provider_ref"], ["is_on_premises", "is_on_premises_ref"], ["isp_name", "isp_name_ref"], ["geodetic_altitude", "geodetic_altitude_ref"], ["pressure_altitude", "pressure_altitude_ref"], ["geodetic_vertical_accuracy", "geodetic_vertical_accuracy_ref"], ["horizontal_accuracy", "horizontal_accuracy_ref"], ["desired_latitude", "latitude_geo_ref"], ["desired_latitude", "latitude_partial_ref"], ["desired_latitude", "lat_long_geo_ref"], ["latitude_geo_ref", "latitude_partial_ref"], ["lat_long_geo_ref", "latitude_geo_ref"], ["lat_long_geo_ref", "latitude_partial_ref"], ["desired_longitude", "longitude_geo_ref"], ["desired_longitude", "longitude_partial_ref"], ["desired_longitude", "lat_long_geo_ref"], ["longitude_geo_ref", "longitude_partial_ref"], ["lat_long_geo_ref", "longitude_geo_ref"], ["lat_long_geo_ref", "longitude_partial_ref"], ["coordinates_geo_ref", "desired_coordinates"], ["desired_geohash", "geohash_geo_ref"], ["desired_latitude", "partial_coordinates"], ["desired_longitude", "partial_coordinates"], ["latitude_geo_ref", "partial_coordinates"], ["longitude_geo_ref", "partial_coordinates"], ["latitude_partial_ref", "partial_coordinates"], ["longitude_partial_ref", "partial_coordinates"], ["lat_long_geo_ref", "partial_coordinates"], ["latitude_geo_ref", "longitude_geo_ref"], ["latitude_geo_ref", "longitude_partial_ref"], ["latitude_partial_ref", "longitude_geo_ref"], ["latitude_partial_ref", "longitude_partial_ref"]],
    "variant" = {
      "field" = "native_owner_kind",
      "required" = false,
      "untagged" = {
        "forbidden" = ["native_owner_ref", "native_geo_ref", "city_ref", "continent_ref", "country_ref", "postal_code_ref", "region_ref", "name_ref", "provider_ref", "is_on_premises_ref", "isp_name_ref", "geodetic_altitude_ref", "pressure_altitude_ref", "geodetic_vertical_accuracy_ref", "horizontal_accuracy_ref", "coordinates_geo_ref", "lat_long_geo_ref", "geohash_geo_ref", "latitude_geo_ref", "longitude_geo_ref", "partial_latitude_geo_ref", "partial_longitude_geo_ref", "latitude_partial_ref", "longitude_partial_ref"],
      },
      "cases" = {
        "primary_host" = ecspect_shared_1,
        "target_host" = ecspect_shared_1,
        "observer" = ecspect_shared_1,
        "source" = ecspect_shared_1,
        "destination" = ecspect_shared_1,
        "client" = ecspect_shared_1,
        "server" = ecspect_shared_1,
        "primary_indicator" = ecspect_shared_1,
        "enrichment_indicator" = ecspect_shared_1,
      },
    },
  },
  references = fun {reference_prefix, source_root, source_prefix, source_variant ? null} =>
    c.fields (std.record.map (fun suffix spec =>
      let original_prefix = std.array.at 1 spec.source.descend in
      let prefix = std.array.generate (fun index =>
        let step = std.array.at index source_prefix in
        if index == std.array.length source_prefix - 1 && std.record.has_field "variant" original_prefix
        then step & {variant = original_prefix.variant}
        else step) (std.array.length source_prefix) in
      let source_value = {root = source_root, descend = prefix @ [std.array.at 2 spec.source.descend]}
        & (if source_variant == null then {} else {variant = source_variant}) in
      {"%{reference_prefix}_%{suffix}" =
        spec & {source | force = source_value}
        & (if std.record.has_field "within" spec
           then {within | force = spec.within & {depth | force = std.array.length source_prefix}}
           else {})}) reference_templates),
}

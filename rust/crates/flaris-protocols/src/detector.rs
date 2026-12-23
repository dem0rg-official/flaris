use flaris_core::ProtocolKind;

/// Zengge / Magic Home BLE Manufacturer Company IDs found in `com.zengge.blev2` advertisements.
pub const ZENGGE_MANUF_ID_LE: u16 = 0x5A00; // 23040
pub const ZENGGE_MANUF_ID_BE: u16 = 0x005A; // 90

/// Automatically identifies a BLE LED strip controller from its advertised name,
/// service UUIDs / service data UUIDs, and manufacturer specific data IDs.
pub fn detect_protocol(advertised_name: &str, service_uuids: &[String]) -> ProtocolKind {
    detect_protocol_full(advertised_name, service_uuids, &[])
}

pub fn detect_protocol_full(
    advertised_name: &str,
    service_uuids: &[String],
    manufacturer_ids: &[u16],
) -> ProtocolKind {
    let lower_name = advertised_name.to_ascii_lowercase();

    // 1. Check Manufacturer Specific Data Company IDs (Zengge broadcasts 0x5A00 / 0x005A even with empty name!).
    for &mid in manufacturer_ids {
        if mid == ZENGGE_MANUF_ID_LE
            || mid == ZENGGE_MANUF_ID_BE
            || (mid & 0x00FF) == 0x005A
            || (mid & 0xFF00) == 0x5A00
        {
            return ProtocolKind::ZenggeLednetWf;
        }
    }

    // 2. Check service UUIDs & service data UUIDs (from advertisement or GATT discovery).
    for uuid in service_uuids {
        let u = uuid.to_ascii_lowercase();
        if u.contains("0000ffff")
            || u.contains("0000fe00")
            || u.contains("0000fff6")
            || u.contains("0000ff01")
            || u.contains("0000ff11")
            || u == "ffff"
            || u == "fe00"
            || u == "fff6"
        {
            return ProtocolKind::ZenggeLednetWf;
        }
        if u.contains("0000fff0")
            || u.contains("0000ffe0")
            || u.contains("0000ffe5")
            || u.contains("0000fff3")
            || u.contains("0000ffe1")
            || u == "fff0"
            || u == "ffe0"
            || u == "ffe5"
        {
            return ProtocolKind::ElkBledom;
        }
    }

    // 3. Check advertised local name patterns for Zengge / Magic Home / Surplife / LEDnetWF.
    if lower_name.starts_with("lednetwf")
        || lower_name.starts_with("iotwf")
        || lower_name.starts_with("iotbt")
        || lower_name.starts_with("ledble")
        || lower_name.starts_with("zghb")
        || lower_name.starts_with("zengge")
        || lower_name.contains("zengge")
        || lower_name.contains("magichome")
        || lower_name.contains("surplife")
        || lower_name.contains("magic_")
        || lower_name.contains("контроллер")
    {
        return ProtocolKind::ZenggeLednetWf;
    }

    // 4. Check advertised local name patterns for wl.smartled / ELK-BLEDOM / MELK / Lotus / Triones.
    if lower_name.starts_with("elk-")
        || lower_name.starts_with("melk")
        || lower_name.starts_with("bledom")
        || lower_name.starts_with("bledob")
        || lower_name.starts_with("lotus")
        || lower_name.starts_with("triones")
        || lower_name.starts_with("qhm-")
        || lower_name.starts_with("led_")
        || lower_name.starts_with("led-")
        || lower_name.contains("bledom")
        || lower_name.contains("smartled")
        || lower_name.contains("happylighting")
        || lower_name.contains("lantern")
    {
        return ProtocolKind::ElkBledom;
    }

    ProtocolKind::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_elk_bledom_by_name_and_uuid() {
        assert_eq!(detect_protocol("ELK-BLEDOM", &[]), ProtocolKind::ElkBledom);
        assert_eq!(detect_protocol("MELK-OA21", &[]), ProtocolKind::ElkBledom);
        assert_eq!(detect_protocol("Triones-A1B2", &[]), ProtocolKind::ElkBledom);
        assert_eq!(
            detect_protocol("", &["0000fff0-0000-1000-8000-00805f9b34fb".into()]),
            ProtocolKind::ElkBledom
        );
    }

    #[test]
    fn detects_zengge_by_manufacturer_id_and_fe00_uuid() {
        // Unnamed Zengge controller advertising only Manufacturer ID 0x5A00 (23040)
        assert_eq!(
            detect_protocol_full("", &[], &[0x5A00]),
            ProtocolKind::ZenggeLednetWf
        );
        assert_eq!(
            detect_protocol_full("", &[], &[0x005A]),
            ProtocolKind::ZenggeLednetWf
        );
        assert_eq!(
            detect_protocol("", &["0000fe00-0000-1000-8000-00805f9b34fb".into()]),
            ProtocolKind::ZenggeLednetWf
        );
        assert_eq!(
            detect_protocol("LEDnetWF0102A3", &[]),
            ProtocolKind::ZenggeLednetWf
        );
    }
}

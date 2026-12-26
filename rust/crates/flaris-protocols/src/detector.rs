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
    let lower_name = advertised_name.trim().to_ascii_lowercase();

    // 1. Specific model name prefixes FIRST (so e.g. ELK-BLEDDM or SP110E is never downgraded by generic fff0/ffe0 UUIDs!)
    if lower_name.starts_with("elk-bleddm") || lower_name.contains("bleddm") {
        return ProtocolKind::ElkBleddm;
    }
    if lower_name.starts_with("elk-bledob") || lower_name.contains("bledob") {
        return ProtocolKind::ElkBledob;
    }
    if lower_name.starts_with("melk") || lower_name.starts_with("modelx") {
        return ProtocolKind::MelkStrip;
    }
    if lower_name.starts_with("sp110e")
        || lower_name.starts_with("sp105e")
        || lower_name.starts_with("sp107e")
        || lower_name.starts_with("sp611e")
        || lower_name.starts_with("banlanx")
    {
        return ProtocolKind::Sp110e;
    }
    if lower_name.starts_with("bj_led")
        || lower_name.starts_with("bj-led")
        || lower_name.contains("mohuan")
    {
        return ProtocolKind::BjLed;
    }
    if lower_name.starts_with("triones")
        || lower_name.starts_with("qhm-")
        || lower_name.starts_with("ledblue")
        || lower_name.contains("happylighting")
    {
        return ProtocolKind::Triones;
    }
    if lower_name.starts_with("govee_")
        || lower_name.starts_with("ihoment_")
        || lower_name.starts_with("gbk_")
        || lower_name.starts_with("midea_led")
    {
        return ProtocolKind::GoveeBle;
    }
    if lower_name.starts_with("lednetwf")
        || lower_name.starts_with("iotwf")
        || lower_name.starts_with("iotbt")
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
    if lower_name.starts_with("elk-")
        || lower_name.starts_with("bledom")
        || lower_name.starts_with("lotus")
        || lower_name.starts_with("ledble")
        || lower_name.starts_with("jackyled")
        || lower_name.starts_with("xrocker")
        || lower_name.starts_with("led_")
        || lower_name.starts_with("led-")
        || lower_name.starts_with("led light strip")
        || lower_name.contains("bledom")
        || lower_name.contains("smartled")
        || lower_name.contains("lantern")
    {
        return ProtocolKind::ElkBledom;
    }

    // 2. Manufacturer Specific Data Company IDs (Zengge broadcasts 0x5A00 / 0x005A even with empty name!)
    for &mid in manufacturer_ids {
        if mid == ZENGGE_MANUF_ID_LE
            || mid == ZENGGE_MANUF_ID_BE
            || (mid & 0x00FF) == 0x005A
            || (mid & 0xFF00) == 0x5A00
        {
            return ProtocolKind::ZenggeLednetWf;
        }
    }

    // 3. Distinctive protocol-specific service UUIDs (from advertisement or GATT discovery)
    for uuid in service_uuids {
        let u = uuid.to_ascii_lowercase();
        if u.contains("00010203-0405-0607-0809-0a0b0c0d") {
            return ProtocolKind::GoveeBle;
        }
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
        if u.contains("0000ffd5") || u.contains("0000ffd9") || u == "ffd5" {
            return ProtocolKind::Triones;
        }
        if u.contains("0000ee01") || u.contains("0000ee02") || u == "ee01" {
            return ProtocolKind::BjLed;
        }
    }

    // 4. Generic ELK-BLEDOM service UUID fallback (`fff0` / `ffe0` / `ffe5`)
    for uuid in service_uuids {
        let u = uuid.to_ascii_lowercase();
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

    ProtocolKind::Unknown
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_elk_variants_without_downgrading_on_fff0() {
        assert_eq!(
            detect_protocol("ELK-BLEDDM 68", &["0000fff0-0000-1000-8000-00805f9b34fb".into()]),
            ProtocolKind::ElkBleddm
        );
        assert_eq!(detect_protocol("ELK-BLEDOB", &[]), ProtocolKind::ElkBledob);
        assert_eq!(detect_protocol("ELK-BLEDOM", &[]), ProtocolKind::ElkBledom);
        assert_eq!(detect_protocol("MELK-OA21", &[]), ProtocolKind::MelkStrip);
    }

    #[test]
    fn detects_other_popular_protocols() {
        assert_eq!(detect_protocol("Triones-A1B2", &[]), ProtocolKind::Triones);
        assert_eq!(detect_protocol("SP110E", &["0000ffe0-0000-1000-8000-00805f9b34fb".into()]), ProtocolKind::Sp110e);
        assert_eq!(detect_protocol("BJ_LED_M", &[]), ProtocolKind::BjLed);
        assert_eq!(detect_protocol("ihoment_H6159_1234", &[]), ProtocolKind::GoveeBle);
        assert_eq!(detect_protocol_full("", &[], &[0x5A00]), ProtocolKind::ZenggeLednetWf);
        assert_eq!(detect_protocol("LEDnetWF0102A3", &[]), ProtocolKind::ZenggeLednetWf);
    }
}

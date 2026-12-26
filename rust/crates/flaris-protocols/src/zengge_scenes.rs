use flaris_core::Rgb;

/// Official Zengge `IOTBT` (`0xAD` / `0x80`) native firmware scene definition (`0xE1 0x01`).
#[derive(Debug, Clone)]
pub struct ZenggeFirmwareScene {
    pub id: u8,
    pub key: &'static str,
    pub name: &'static str,
    pub name_en: &'static str,
    pub category: &'static str,
    pub perform_mode: u8,
    pub other_mode: u8,
    pub direction: u8,
    pub density: u8,
    pub default_speed: u8,
    pub default_palette: &'static [u32],
}

pub const ZENGGE_FIRMWARE_SCENES: &[ZenggeFirmwareScene] = &[
    // --- Жизнь / Life (1..10) ---
    ZenggeFirmwareScene { id: 1, key: "zg_game", name: "Игра", name_en: "Game", category: "life", perform_mode: 0x01, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF3D7F, 0x00E5FF, 0x7C4DFF, 0xFFD600] },
    ZenggeFirmwareScene { id: 2, key: "zg_party", name: "Вечеринка", name_en: "Party", category: "life", perform_mode: 0x03, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFF9100, 0x00E676, 0x2979FF, 0xD500F9] },
    ZenggeFirmwareScene { id: 3, key: "zg_trend", name: "Тренд", name_en: "Trend", category: "life", perform_mode: 0x14, other_mode: 0x00, direction: 1, density: 100, default_speed: 65, default_palette: &[0x00F5A0, 0x00D9F5, 0x9D6BFF] },
    ZenggeFirmwareScene { id: 4, key: "zg_sports", name: "Спорт", name_en: "Sports", category: "life", perform_mode: 0x05, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0x9D6BFF, 0xFF4D79, 0x38E8FF, 0x00E676] },
    ZenggeFirmwareScene { id: 5, key: "zg_holiday", name: "Праздник (Радуга)", name_en: "Holiday (Rainbow)", category: "life", perform_mode: 0x02, other_mode: 0x02, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF0000, 0xFF7F00, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0x8B00FF] },
    ZenggeFirmwareScene { id: 6, key: "zg_dating", name: "Свидание", name_en: "Dating", category: "life", perform_mode: 0x09, other_mode: 0x00, direction: 1, density: 100, default_speed: 65, default_palette: &[0xFF4D79, 0xFF80AB, 0xEA80FC, 0xFFB84D] },
    ZenggeFirmwareScene { id: 7, key: "zg_meditation", name: "Медитация", name_en: "Meditation", category: "life", perform_mode: 0x02, other_mode: 0x00, direction: 1, density: 100, default_speed: 45, default_palette: &[0x00E5FF, 0x536DFE] },
    ZenggeFirmwareScene { id: 8, key: "zg_work", name: "Работа", name_en: "Work", category: "life", perform_mode: 0x03, other_mode: 0x00, direction: 1, density: 100, default_speed: 45, default_palette: &[0x80DEEA, 0xFFFFFF] },
    ZenggeFirmwareScene { id: 9, key: "zg_birthday", name: "День рождения", name_en: "Birthday", category: "life", perform_mode: 0x08, other_mode: 0x00, direction: 1, density: 100, default_speed: 40, default_palette: &[0xFF1744, 0xFF9100, 0xFFD600] },
    ZenggeFirmwareScene { id: 10, key: "zg_dinner", name: "Ужин", name_en: "Dinner", category: "life", perform_mode: 0x06, other_mode: 0x00, direction: 1, density: 100, default_speed: 60, default_palette: &[0xFFB74D, 0xFF7043, 0xFF4081] },

    // --- Природа / Nature (11..24) ---
    ZenggeFirmwareScene { id: 11, key: "zg_iceland", name: "Лёд Исландии", name_en: "Iceland Blue", category: "nature", perform_mode: 0x03, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0x00E5FF, 0x2979FF, 0xB3E5FC] },
    ZenggeFirmwareScene { id: 12, key: "zg_glacier", name: "Ледник", name_en: "Glacier Express", category: "nature", perform_mode: 0x06, other_mode: 0x00, direction: 1, density: 100, default_speed: 70, default_palette: &[0x18FFFF, 0x00E676] },
    ZenggeFirmwareScene { id: 13, key: "zg_firefly", name: "Ночь светлячков", name_en: "Firefly Night", category: "nature", perform_mode: 0x0C, other_mode: 0x01, direction: 1, density: 100, default_speed: 60, default_palette: &[0x2979FF, 0xB388FF] },
    ZenggeFirmwareScene { id: 14, key: "zg_grass", name: "Зелёный луг", name_en: "Green Grass", category: "nature", perform_mode: 0x09, other_mode: 0x00, direction: 1, density: 100, default_speed: 65, default_palette: &[0x00E676, 0xAEEA00] },
    ZenggeFirmwareScene { id: 15, key: "zg_aurora", name: "Северное сияние", name_en: "Northern Lights", category: "nature", perform_mode: 0x02, other_mode: 0x00, direction: 1, density: 100, default_speed: 70, default_palette: &[0x00F5A0, 0x00D9F5, 0x7C4DFF] },
    ZenggeFirmwareScene { id: 16, key: "zg_dream_meteor", name: "Метеор мечты", name_en: "Dream Meteor", category: "nature", perform_mode: 0x12, other_mode: 0x01, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFFD600, 0xFF6D00, 0x00E5FF, 0xD500F9, 0xFFFFFF] },
    ZenggeFirmwareScene { id: 17, key: "zg_spring", name: "Ранняя весна", name_en: "Early Spring", category: "nature", perform_mode: 0x16, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0x00E5FF, 0x00E676, 0x69F0AE] },
    ZenggeFirmwareScene { id: 18, key: "zg_autumn", name: "Поздняя осень", name_en: "Late Autumn", category: "nature", perform_mode: 0x16, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0xFF6D00, 0xFFD600, 0xFF1744] },
    ZenggeFirmwareScene { id: 19, key: "zg_midnight", name: "Ночной мегаполис", name_en: "Midnight City", category: "nature", perform_mode: 0x14, other_mode: 0x00, direction: 2, density: 100, default_speed: 65, default_palette: &[0xFFAB00, 0xFF1744, 0xFF007F, 0x7C4DFF] },
    ZenggeFirmwareScene { id: 20, key: "zg_volcano", name: "Вулкан", name_en: "Volcanic Eruption", category: "nature", perform_mode: 0x13, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFFD600, 0xFF6D00, 0xFF1744] },
    ZenggeFirmwareScene { id: 21, key: "zg_starry", name: "Звёздное небо", name_en: "Starry Night Sky", category: "nature", perform_mode: 0x0D, other_mode: 0x02, direction: 1, density: 100, default_speed: 60, default_palette: &[0xFFD600, 0xFFFFFF] },
    ZenggeFirmwareScene { id: 22, key: "zg_thunder", name: "Гроза и молния", name_en: "Lightning & Thunder", category: "nature", perform_mode: 0x0B, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFFFFFF, 0x00E5FF] },
    ZenggeFirmwareScene { id: 23, key: "zg_meteor", name: "Метеоритный дождь", name_en: "Meteor Shower", category: "nature", perform_mode: 0x11, other_mode: 0x01, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFFAB00, 0xFFFFFF] },
    ZenggeFirmwareScene { id: 24, key: "zg_fireworks", name: "Фейерверк", name_en: "Dream Fireworks", category: "nature", perform_mode: 0x10, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x00E5FF, 0xD500F9, 0xFFFFFF] },

    // --- Праздники / Festival (25..36) ---
    ZenggeFirmwareScene { id: 25, key: "zg_xmas1", name: "Рождество 1", name_en: "Christmas 1", category: "festival", perform_mode: 0x03, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFFD600, 0x00E676, 0x2979FF, 0x9D6BFF] },
    ZenggeFirmwareScene { id: 26, key: "zg_xmas2", name: "Рождество 2", name_en: "Christmas 2", category: "festival", perform_mode: 0x66, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFFFFFF, 0x00E676, 0xFFFFFF] },
    ZenggeFirmwareScene { id: 27, key: "zg_halloween1", name: "Хэллоуин 1", name_en: "Halloween 1", category: "festival", perform_mode: 0x15, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0x00E5FF, 0x00E676, 0xFF6D00, 0x9D6BFF, 0x3D5AFE] },
    ZenggeFirmwareScene { id: 28, key: "zg_halloween2", name: "Хэллоуин 2", name_en: "Halloween 2", category: "festival", perform_mode: 0x65, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFF6D00, 0x7C4DFF, 0x00E676] },
    ZenggeFirmwareScene { id: 29, key: "zg_valentine", name: "День Валентина", name_en: "Valentine's Day", category: "festival", perform_mode: 0x08, other_mode: 0x00, direction: 1, density: 100, default_speed: 40, default_palette: &[0xFF1744, 0xFF4081] },
    ZenggeFirmwareScene { id: 30, key: "zg_thanksgiving", name: "День благодарения", name_en: "Thanksgiving", category: "festival", perform_mode: 0x06, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0xFFD600, 0xFF6D00, 0x00E5FF, 0xD500F9] },
    ZenggeFirmwareScene { id: 31, key: "zg_mothers", name: "День матери", name_en: "Mother's Day", category: "festival", perform_mode: 0x02, other_mode: 0x00, direction: 1, density: 100, default_speed: 70, default_palette: &[0xFF4081, 0xF8BBD0, 0xBA68C8] },
    ZenggeFirmwareScene { id: 32, key: "zg_forest_day", name: "День леса", name_en: "Forest Day", category: "festival", perform_mode: 0x09, other_mode: 0x00, direction: 1, density: 100, default_speed: 70, default_palette: &[0x00E5FF, 0x00E676, 0xC6FF00] },
    ZenggeFirmwareScene { id: 33, key: "zg_fathers", name: "День отца", name_en: "Father's Day", category: "festival", perform_mode: 0x0A, other_mode: 0x00, direction: 1, density: 100, default_speed: 50, default_palette: &[0x2979FF, 0x00E5FF] },
    ZenggeFirmwareScene { id: 34, key: "zg_new_year", name: "Новый год", name_en: "New Year", category: "festival", perform_mode: 0x03, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0xFFD600, 0xFF007F] },
    ZenggeFirmwareScene { id: 35, key: "zg_childrens", name: "Детский праздник", name_en: "Children's Day", category: "festival", perform_mode: 0x07, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF5252, 0xFFD740, 0x69F0AE, 0x40C4FF] },
    ZenggeFirmwareScene { id: 36, key: "zg_easter", name: "Пасха", name_en: "Easter", category: "festival", perform_mode: 0x06, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0x00E676, 0xFFAB00, 0xFF1744, 0xD500F9, 0x2979FF] },

    // --- Атмосфера / Atmosphere (37..46) ---
    ZenggeFirmwareScene { id: 37, key: "zg_summer", name: "Летняя идиллия", name_en: "Summer Idyll", category: "atmosphere", perform_mode: 0x09, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0x00E676, 0x00E5FF, 0xFFD600] },
    ZenggeFirmwareScene { id: 38, key: "zg_sea_dream", name: "Морской сон", name_en: "Sea Dream", category: "atmosphere", perform_mode: 0x01, other_mode: 0x00, direction: 1, density: 100, default_speed: 70, default_palette: &[0xD500F9, 0xFF4081, 0x2979FF, 0x00E5FF] },
    ZenggeFirmwareScene { id: 39, key: "zg_love_dreams", name: "Любовь и мечты", name_en: "Love & Dreams", category: "atmosphere", perform_mode: 0x0F, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0xFF4081, 0xFF1744, 0xAA00FF] },
    ZenggeFirmwareScene { id: 40, key: "zg_fishing", name: "Весенний бриз", name_en: "Spring Breeze", category: "atmosphere", perform_mode: 0x0A, other_mode: 0x00, direction: 1, density: 100, default_speed: 50, default_palette: &[0xC6FF00, 0xFFAB00, 0xFF6D00] },
    ZenggeFirmwareScene { id: 41, key: "zg_neon_world", name: "Неоновый мир", name_en: "Neon World", category: "atmosphere", perform_mode: 0x0F, other_mode: 0x00, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF6D00, 0xFFD600, 0x00E676, 0x2979FF, 0xD500F9] },
    ZenggeFirmwareScene { id: 42, key: "zg_dreamland", name: "Страна чудес", name_en: "Dreamland", category: "atmosphere", perform_mode: 0x0A, other_mode: 0x00, direction: 1, density: 100, default_speed: 50, default_palette: &[0xFFD600, 0xFF6D00, 0xFF007F, 0xD500F9, 0x7C4DFF] },
    ZenggeFirmwareScene { id: 43, key: "zg_summer_wind", name: "Летний ветер", name_en: "Summer Wind", category: "atmosphere", perform_mode: 0x06, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0xFFD600, 0x00E676, 0x00E5FF] },
    ZenggeFirmwareScene { id: 44, key: "zg_planet", name: "Полёт к планетам", name_en: "Planet Journey", category: "atmosphere", perform_mode: 0x12, other_mode: 0x00, direction: 1, density: 100, default_speed: 75, default_palette: &[0x7C4DFF, 0xFF4081, 0x00E5FF, 0x2979FF] },
    ZenggeFirmwareScene { id: 45, key: "zg_warning", name: "Сигнал (Маяк)", name_en: "Warning Beacon", category: "atmosphere", perform_mode: 0x0E, other_mode: 0x00, direction: 1, density: 100, default_speed: 50, default_palette: &[0xFF1744, 0x2979FF] },
    ZenggeFirmwareScene { id: 46, key: "zg_collision", name: "Столкновение цветов", name_en: "Color Collision", category: "atmosphere", perform_mode: 0x04, other_mode: 0x01, direction: 1, density: 100, default_speed: 80, default_palette: &[0xFF1744, 0x2979FF] },
];

pub fn find_zengge_scene(key: &str) -> Option<&'static ZenggeFirmwareScene> {
    ZENGGE_FIRMWARE_SCENES.iter().find(|s| s.key == key)
}

pub fn scene_palette_rgbs(scene: &ZenggeFirmwareScene) -> Vec<Rgb> {
    scene
        .default_palette
        .iter()
        .copied()
        .map(Rgb::from_hex)
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Id,
}

impl Lang {
    pub fn toggle(self) -> Self {
        match self {
            Lang::En => Lang::Id,
            Lang::Id => Lang::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "EN",
            Lang::Id => "ID",
        }
    }
}

/// String bilingual; dipilih saat render sesuai bahasa aktif.
#[derive(Clone, Copy, Debug)]
pub struct LStr {
    pub en: &'static str,
    pub id: &'static str,
}

impl LStr {
    pub const fn new(en: &'static str, id: &'static str) -> Self {
        Self { en, id }
    }

    pub fn get(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => self.en,
            Lang::Id => self.id,
        }
    }
}

macro_rules! lstr {
    ($name:ident, $en:expr, $id:expr) => {
        pub const $name: LStr = LStr::new($en, $id);
    };
}

/// Seluruh teks UI. Panel deskripsi objek ada di poi.rs.
pub mod t {
    use super::LStr;

    lstr!(OBJECTS, "Objects", "Objek");
    lstr!(INFO, "Info", "Info");
    lstr!(HELP_TITLE, "Help", "Bantuan");
    lstr!(PAUSED, "PAUSED", "JEDA");
    lstr!(RUNNING, "RUNNING", "JALAN");
    lstr!(FOLLOWING, "following", "mengikuti");

    lstr!(F_MASS, "Mass", "Massa");
    lstr!(F_DISTANCE, "Distance", "Jarak");
    lstr!(F_DISCOVERY, "Discovery", "Penemuan");
    lstr!(F_SUBS, "Sub-objects", "Sub-objek");

    lstr!(K_SMBH, "Supermassive black hole", "Lubang hitam supermasif");
    lstr!(K_STAR, "Star (home system)", "Bintang (tata surya kita)");
    lstr!(K_STAR_CLOUD, "Star cloud", "Awan bintang");
    lstr!(K_NEBULA, "Star-forming nebula", "Nebula pembentukan bintang");
    lstr!(K_GLOBULAR, "Globular cluster", "Gugus bola");
    lstr!(K_SATELLITE, "Satellite galaxy", "Galaksi satelit");
    lstr!(K_EXOPLANET, "Exoplanet candidate", "Kandidat eksoplanet");
    lstr!(K_RING, "Star-forming ring", "Cincin pembentukan bintang");
    lstr!(K_BAR, "Galactic bar", "Batang galaksi");

    lstr!(
        HINTS,
        "?:help  g:galaxy  Tab:pane  Enter:focus  Esc:overview  Space:pause  q:quit",
        "?:bantuan  g:galaksi  Tab:panel  Enter:fokus  Esc:ikhtisar  Spasi:jeda  q:keluar"
    );
    lstr!(
        NO_TRUECOLOR,
        "! terminal without truecolor — colors degraded",
        "! terminal tanpa truecolor — warna menurun"
    );

    pub const HELP_LINES: &[(LStr, LStr)] = &[
        (
            LStr::new("q / Ctrl-C", "q / Ctrl-C"),
            LStr::new("quit", "keluar"),
        ),
        (
            LStr::new("Space", "Spasi"),
            LStr::new("pause / resume", "jeda / lanjut"),
        ),
        (
            LStr::new("+ / -", "+ / -"),
            LStr::new("simulation speed ×2 / ÷2", "laju simulasi ×2 / ÷2"),
        ),
        (
            LStr::new(", / .", ", / ."),
            LStr::new(
                "scrub time ±5 Myr (paused)",
                "geser waktu ±5 Myr (saat jeda)",
            ),
        ),
        (
            LStr::new("Tab", "Tab"),
            LStr::new(
                "switch pane: list <-> viewport",
                "ganti panel: daftar <-> viewport",
            ),
        ),
        (
            LStr::new("Up/Down", "Atas/Bawah"),
            LStr::new("select object (list pane)", "pilih objek (panel daftar)"),
        ),
        (
            LStr::new("Enter", "Enter"),
            LStr::new("focus camera on object", "fokuskan kamera ke objek"),
        ),
        (
            LStr::new("Arrows", "Panah"),
            LStr::new("pan (viewport pane)", "geser pandangan (panel viewport)"),
        ),
        (
            LStr::new("z / x", "z / x"),
            LStr::new(
                "zoom in / out (also PgUp/PgDn)",
                "perbesar / perkecil (juga PgUp/PgDn)",
            ),
        ),
        (
            LStr::new("[ / ]", "[ / ]"),
            LStr::new("exposure down / up", "exposure turun / naik"),
        ),
        (
            LStr::new("r", "r"),
            LStr::new("reset camera to overview", "reset kamera ke ikhtisar"),
        ),
        (
            LStr::new("Esc", "Esc"),
            LStr::new("release focus / close help", "lepas fokus / tutup bantuan"),
        ),
        (
            LStr::new("g", "g"),
            LStr::new("next galaxy", "galaksi berikutnya"),
        ),
        (
            LStr::new("l", "l"),
            LStr::new("toggle language EN/ID", "ganti bahasa EN/ID"),
        ),
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_help_lines_bilingual() {
        for (k, v) in t::HELP_LINES {
            assert!(!k.en.is_empty() && !k.id.is_empty());
            assert!(!v.en.is_empty() && !v.id.is_empty());
        }
    }
}

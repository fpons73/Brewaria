//! Maps Spanish country names to the flag codes shipped in `src/assets/flags`
//! (ISO 3166-1 alpha-2, lowercase, plus `gb-eng` / `gb-wls` for UK nations).

/// Spanish names (normalized: lowercase, no accents) and their flag code.
const CODES: &[(&str, &str)] = &[
    ("afganistan", "af"),
    ("albania", "al"),
    ("alemania", "de"),
    ("andorra", "ad"),
    ("angola", "ao"),
    ("arabia saudi", "sa"),
    ("argelia", "dz"),
    ("argentina", "ar"),
    ("armenia", "am"),
    ("australia", "au"),
    ("austria", "at"),
    ("azerbaiyan", "az"),
    ("belgica", "be"),
    ("belice", "bz"),
    ("bielorrusia", "by"),
    ("bolivia", "bo"),
    ("bosnia", "ba"),
    ("bosnia y herzegovina", "ba"),
    ("brasil", "br"),
    ("bulgaria", "bg"),
    ("camboya", "kh"),
    ("camerun", "cm"),
    ("canada", "ca"),
    ("chile", "cl"),
    ("china", "cn"),
    ("chipre", "cy"),
    ("colombia", "co"),
    ("corea del sur", "kr"),
    ("costa rica", "cr"),
    ("croacia", "hr"),
    ("cuba", "cu"),
    ("dinamarca", "dk"),
    ("ecuador", "ec"),
    ("egipto", "eg"),
    ("el salvador", "sv"),
    ("escocia", "gb-sct"),
    ("eslovaquia", "sk"),
    ("eslovenia", "si"),
    ("espana", "es"),
    ("estados unidos", "us"),
    ("eeuu", "us"),
    ("ee.uu.", "us"),
    ("usa", "us"),
    ("estonia", "ee"),
    ("etiopia", "et"),
    ("filipinas", "ph"),
    ("finlandia", "fi"),
    ("francia", "fr"),
    ("gales", "gb-wls"),
    ("georgia", "ge"),
    ("grecia", "gr"),
    ("guatemala", "gt"),
    ("holanda", "nl"),
    ("paises bajos", "nl"),
    ("honduras", "hn"),
    ("hungria", "hu"),
    ("india", "in"),
    ("indonesia", "id"),
    ("inglaterra", "gb-eng"),
    ("irlanda", "ie"),
    ("irlanda del norte", "gb"),
    ("islandia", "is"),
    ("israel", "il"),
    ("italia", "it"),
    ("jamaica", "jm"),
    ("japon", "jp"),
    ("kenia", "ke"),
    ("laos", "la"),
    ("letonia", "lv"),
    ("libano", "lb"),
    ("lituania", "lt"),
    ("luxemburgo", "lu"),
    ("macedonia del norte", "mk"),
    ("malasia", "my"),
    ("malta", "mt"),
    ("marruecos", "ma"),
    ("mauricio", "mu"),
    ("mexico", "mx"),
    ("moldavia", "md"),
    ("monaco", "mc"),
    ("mongolia", "mn"),
    ("montenegro", "me"),
    ("namibia", "na"),
    ("nepal", "np"),
    ("nicaragua", "ni"),
    ("nigeria", "ng"),
    ("noruega", "no"),
    ("nueva zelanda", "nz"),
    ("panama", "pa"),
    ("paraguay", "py"),
    ("peru", "pe"),
    ("polonia", "pl"),
    ("portugal", "pt"),
    ("puerto rico", "pr"),
    ("reino unido", "gb"),
    ("rep. checa", "cz"),
    ("republica checa", "cz"),
    ("chequia", "cz"),
    ("rep. dominicana", "do"),
    ("republica dominicana", "do"),
    ("reunion", "re"),
    ("rumania", "ro"),
    ("rusia", "ru"),
    ("serbia", "rs"),
    ("singapur", "sg"),
    ("sudafrica", "za"),
    ("suecia", "se"),
    ("suiza", "ch"),
    ("tailandia", "th"),
    ("taiwan", "tw"),
    ("tanzania", "tz"),
    ("tunez", "tn"),
    ("turquia", "tr"),
    ("ucrania", "ua"),
    ("uganda", "ug"),
    ("uruguay", "uy"),
    ("venezuela", "ve"),
    ("vietnam", "vn"),
];

/// Lowercases and strips Spanish accents so lookups ignore case and diacritics.
fn normalize(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Flag code for a Spanish country name, if known.
pub fn code_for(name: &str) -> Option<&'static str> {
    let key = normalize(name);
    CODES
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, code)| *code)
}

#[cfg(test)]
mod tests {
    use super::code_for;

    #[test]
    fn spain_maps_to_es_ignoring_case_and_accents() {
        assert_eq!(code_for("España"), Some("es"));
        assert_eq!(code_for("  ESPAÑA "), Some("es"));
        assert_eq!(code_for("Espana"), Some("es"));
    }

    #[test]
    fn uk_nations_use_subdivision_codes() {
        assert_eq!(code_for("Inglaterra"), Some("gb-eng"));
        assert_eq!(code_for("Gales"), Some("gb-wls"));
        assert_eq!(code_for("Escocia"), Some("gb-sct"));
    }

    #[test]
    fn every_country_of_the_real_collection_except_nomad_has_a_code() {
        for name in [
            "Alemania",
            "Argentina",
            "Australia",
            "Austria",
            "Bolivia",
            "Bélgica",
            "Canadá",
            "China",
            "Colombia",
            "Croacia",
            "Dinamarca",
            "Escocia",
            "España",
            "Estonia",
            "Finlandia",
            "Francia",
            "Gales",
            "Grecia",
            "Holanda",
            "Hungría",
            "Inglaterra",
            "Irlanda",
            "Islandia",
            "Italia",
            "Jamaica",
            "Japón",
            "Letonia",
            "Marruecos",
            "Mauricio",
            "México",
            "Noruega",
            "Nueva Zelanda",
            "Perú",
            "Polonia",
            "Portugal",
            "Rep. Checa",
            "Rep. Dominicana",
            "Reunión",
            "Rumanía",
            "Singapur",
            "Suecia",
            "Suiza",
            "Tailandia",
            "USA",
            "Ucrania",
            "Venezuela",
            "Vietnam",
        ] {
            assert!(code_for(name).is_some(), "{name} has no flag code");
        }
        assert_eq!(code_for("Nómada"), None);
    }
}

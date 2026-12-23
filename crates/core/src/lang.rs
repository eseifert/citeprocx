//! Language codes and the primary dialect of each language.

/// A language code in its usual spelling, such as `de`, `de-AT` or
/// `sr-Latn-RS`. Anything after the region is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lang(String);

impl Default for Lang {
    fn default() -> Self {
        Lang("en-US".to_owned())
    }
}

impl Lang {
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split(['-', '_']).peekable();
        let letters = |s: &str| s.bytes().all(|b| b.is_ascii_alphabetic());
        let language = parts
            .next()
            .filter(|s| (2..=3).contains(&s.len()) && letters(s))?;
        let mut code = language.to_ascii_lowercase();
        if let Some(script) = parts.next_if(|s| s.len() == 4 && letters(s)) {
            let (first, rest) = script.split_at_checked(1)?;
            code.push('-');
            code.push_str(&first.to_ascii_uppercase());
            code.push_str(&rest.to_ascii_lowercase());
        }
        let region = |s: &str| {
            (s.len() == 2 && letters(s)) || (s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit()))
        };
        if let Some(region) = parts.next_if(|s| region(s)) {
            code.push('-');
            code.push_str(&region.to_ascii_uppercase());
        }
        Some(Lang(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The language without script and region.
    pub fn language(&self) -> &str {
        self.0.split('-').next().unwrap_or_default()
    }

    pub fn is_language_only(&self) -> bool {
        !self.0.contains('-')
    }

    /// The dialect whose locale file stands for the whole language.
    pub fn primary(&self) -> Self {
        let language = self.language();
        // For most languages the code of the country is that of the language.
        let region = match language {
            "ar" | "eu" | "la" => return Lang(language.to_owned()),
            "ca" => "AD",
            "cs" => "CZ",
            "cy" => "GB",
            "da" => "DK",
            "el" => "GR",
            "en" => "US",
            "et" => "EE",
            "fa" => "IR",
            "gl" => "ES",
            "he" => "IL",
            "hi" => "IN",
            "hy" => "AM",
            "ja" => "JP",
            "km" => "KH",
            "ko" => "KR",
            "ms" => "MY",
            "nb" | "nn" => "NO",
            "af" => "ZA",
            "bal" | "brh" | "pa" => "PK",
            "lij" => "IT",
            "sl" => "SI",
            "sr" => "Latn-RS",
            "sv" => "SE",
            "tl" => "PH",
            "uk" => "UA",
            "vi" => "VN",
            "zh" => "CN",
            _ => return Lang(format!("{language}-{}", language.to_ascii_uppercase())),
        };
        Lang(format!("{language}-{region}"))
    }

    /// The locale files to look at, the most specific one first.
    pub fn fallback(&self) -> Vec<Self> {
        let mut chain = Vec::with_capacity(3);
        if !self.is_language_only() {
            chain.push(self.clone());
        }
        for lang in [self.primary(), Lang::default()] {
            if !chain.contains(&lang) {
                chain.push(lang);
            }
        }
        chain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_codes() {
        let parse = |text| Lang::parse(text).map(|l| l.0);
        assert_eq!(parse("DE_at").as_deref(), Some("de-AT"));
        assert_eq!(parse("sr-latn-rs").as_deref(), Some("sr-Latn-RS"));
        assert_eq!(parse("es-419").as_deref(), Some("es-419"));
        assert_eq!(parse("en-US-x-sort-ja").as_deref(), Some("en-US"));
        assert_eq!(
            [parse(""), parse("x"), parse("../../etc"), parse("é-é")],
            [const { None }; 4]
        );
    }

    #[test]
    fn falls_back_to_the_primary_dialect_and_english() {
        let chain = |text| -> Vec<String> {
            Lang::parse(text)
                .unwrap()
                .fallback()
                .into_iter()
                .map(|l| l.0)
                .collect()
        };
        assert_eq!(chain("de-AT"), ["de-AT", "de-DE", "en-US"]);
        assert_eq!(chain("fr"), ["fr-FR", "en-US"]);
        assert_eq!(chain("en-US"), ["en-US"]);
        assert_eq!(chain("eu"), ["eu", "en-US"]);
    }
}

use serde::{Serialize, Deserialize};

#[derive(Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Language {
    English,
    #[default]
    Hungarian,
    German,
    French,
    Finnish,
    Spanish,
    Greek,
    Italian,
    Japanese,
    Tibetan,
    Burmese,
    Vietnamese,
}

impl Language {
    pub fn english_name(self) -> &'static str {
        match self {
            Language::English => "english",
            Language::Hungarian => "hungarian",
            Language::German => "german",
            Language::French => "french",
            Language::Finnish => "finnish",
            Language::Spanish => "spanish",
            Language::Greek => "greek",
            Language::Italian => "italian",
            Language::Japanese => "japanese",
            Language::Tibetan => "tibetan",
            Language::Burmese => "burmese",
            Language::Vietnamese => "vietnamese",
        }
    }

    pub fn from_english_name(s: &str) -> Option<Self> {
        match s {
            "english" => Some(Language::English),
            "hungarian" => Some(Language::Hungarian),
            "german" => Some(Language::German),
            "french" => Some(Language::French),
            "finnish" => Some(Language::Finnish),
            "spanish" => Some(Language::Spanish),
            "greek" => Some(Language::Greek),
            "italian" => Some(Language::Italian),
            "japanese" => Some(Language::Japanese),
            "tibetan" => Some(Language::Tibetan),
            "burmese" => Some(Language::Burmese),
            "vietnamese" => Some(Language::Vietnamese),
            _ => None,
        }
    }
}

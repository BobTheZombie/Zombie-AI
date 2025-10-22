use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Language {
    C,
    Cpp,
    Rust,
    Assembly,
    Python,
    Bash,
    Other(String),
}

impl Language {
    pub fn display_name(&self) -> String {
        match self {
            Language::C => "C".to_string(),
            Language::Cpp => "C++".to_string(),
            Language::Rust => "Rust".to_string(),
            Language::Assembly => "Assembly".to_string(),
            Language::Python => "Python".to_string(),
            Language::Bash => "Bash".to_string(),
            Language::Other(value) => value.clone(),
        }
    }

    pub fn from_extension(ext: &str) -> Self {
        match ext {
            "c" => Language::C,
            "cpp" | "cxx" | "cc" => Language::Cpp,
            "rs" => Language::Rust,
            "s" | "asm" => Language::Assembly,
            "py" => Language::Python,
            "sh" | "bash" => Language::Bash,
            other => Language::Other(other.to_string()),
        }
    }

    pub fn default_build_targets(&self) -> Vec<String> {
        match self {
            Language::C => vec!["gcc".to_string()],
            Language::Cpp => vec!["g++".to_string()],
            Language::Rust => vec!["cargo".to_string()],
            Language::Assembly => vec!["nasm".to_string()],
            Language::Python => vec!["python".to_string()],
            Language::Bash => vec!["bash".to_string()],
            Language::Other(_) => vec![],
        }
    }
}

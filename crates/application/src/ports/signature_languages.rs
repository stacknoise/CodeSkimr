//! How a language writes the default value of a parameter in a signature (ADR 0262).

/// The marks that tell a value from a name in the signature of one language. The default is what
/// most languages do: a value starts at `=`, a colon starts one only before a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignatureRules {
    /// Whether the colon of a keyword parameter starts a value also before a name (`b: FOO` in
    /// Ruby); a bare `b:` stays. Without it, only a colon before a number starts one.
    pub colon_value: bool,
    /// Marks that end the signature before anything else is read (`:=` of Go); the rest is dropped.
    pub stop_marks: Vec<String>,
    /// Marks that start a default value, taken from `[arguments].defaults` of the pack.
    pub start_marks: Vec<String>,
}

impl Default for SignatureRules {
    fn default() -> Self {
        Self {
            colon_value: false,
            stop_marks: Vec::new(),
            start_marks: vec![crate::consts::SIGNATURE_ASSIGN_MARK.to_owned()],
        }
    }
}

/// Tells how each language writes default values in a signature. Language knowledge lives in the
/// packs (`[signature]` of `language.toml`), so the core asks instead of keeping a list.
pub trait SignatureLanguages: Send + Sync {
    /// The rules of `language`; the defaults for a language that no pack describes.
    fn rules(&self, language: &str) -> SignatureRules;
}

/// The same rules for every language, for tests and for callers that need no pack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FixedSignatureLanguages(pub SignatureRules);

impl SignatureLanguages for FixedSignatureLanguages {
    fn rules(&self, _language: &str) -> SignatureRules {
        self.0.clone()
    }
}

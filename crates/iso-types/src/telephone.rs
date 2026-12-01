mod data;

impl crate::CallingCode {
    /// Splits a leading international calling code from its untouched remainder.
    ///
    /// The input must start with `+` followed by a known calling code. This
    /// matches geographic and global service codes. The remainder can be empty
    /// and is not normalized or validated as a subscriber number.
    ///
    /// ```
    /// use iso_types::CallingCode;
    ///
    /// assert_eq!(CallingCode::split_prefix("+35891234567x42"), Some((CallingCode::C358, "91234567x42")));
    /// assert_eq!(CallingCode::split_prefix("091234567"), None);
    /// ```
    pub fn split_prefix(text: &str) -> Option<(Self, &str)> {
        use strum::VariantArray as _;

        text.strip_prefix('+')?;
        Self::VARIANTS
            .iter()
            .find_map(|&code| text.strip_prefix(code.code()).map(|rest| (code, rest)))
    }
}

#[cfg(feature = "phone-numbers")]
impl TryFrom<crate::Iso3166_1> for phonenumber::country::Id {
    type Error = crate::ParseIsoCodeError;
    fn try_from(value: crate::Iso3166_1) -> Result<Self, Self::Error> {
        value.code().parse().map_err(|_| crate::ParseIsoCodeError {
            standard: "phone-region",
            input: value.code().to_owned(),
        })
    }
}

#[cfg(feature = "phone-numbers")]
impl TryFrom<phonenumber::country::Id> for crate::Iso3166_1 {
    type Error = crate::ParseIsoCodeError;
    fn try_from(value: phonenumber::country::Id) -> Result<Self, Self::Error> {
        value.as_ref().parse()
    }
}

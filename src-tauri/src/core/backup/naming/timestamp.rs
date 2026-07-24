use std::{fmt::Display, str::FromStr};

use crate::core::BackupNameError;

/// A backup id is a unique id within the profile
/// Currently it's a zero-padded, 4-digit number like '0123'
#[derive(Debug, Clone, PartialEq)]
pub struct Timestamp(String);

impl Timestamp {
    pub fn get(&self) -> &str {
        self.0.as_str()
    }
}

impl Display for Timestamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get())
    }
}

impl FromStr for Timestamp {
    type Err = BackupNameError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let len_cond = s.len() == 14;
        let digit_cond = s.chars().all(|c| c.is_ascii_digit());
        if !(len_cond && digit_cond) {
            return Err(BackupNameError::IncorrectFormat(format!(
                "{} is not a timestamp",
                s
            )));
        }

        Ok(Timestamp(s.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_to_from_str() -> Result<(), Box<dyn Error>> {
        let ts = "20260715082059".parse::<Timestamp>()?;
        assert_eq!(ts, Timestamp("20260715082059".into()));
        assert_eq!(ts.to_string(), "20260715082059");

        let ts = "A1023922312359".parse::<Timestamp>();
        match ts {
            Err(BackupNameError::IncorrectFormat(_)) => (),
            _ => panic!("The format is not a timestamp but no error occured"),
        }

        Ok(())
    }
}

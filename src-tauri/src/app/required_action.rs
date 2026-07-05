use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
pub enum RequiredAction {
    Ok,
    NeedConfirm { message: String },
    ShowError { message: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let val = RequiredAction::NeedConfirm {
            message: "Confirm!".to_string(),
        };
        // let val = RequiredAction::Ok;
        let json_str = serde_json::to_string(&val).unwrap();
        println!("{json_str}");
    }
}

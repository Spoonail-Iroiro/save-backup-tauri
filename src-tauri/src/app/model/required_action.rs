use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", content = "message")]
pub enum RequiredAction {
    Ok,
    NeedConfirm(String),
    ShowError(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        // let val = RequiredAction::NeedConfirm("Confirm!".to_string());
        let val = RequiredAction::Ok;
        let json_str = serde_json::to_string(&val).unwrap();
        println!("{json_str}");
    }
}

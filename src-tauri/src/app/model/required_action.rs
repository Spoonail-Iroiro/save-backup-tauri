use serde::Serialize;
use specta::Type;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(tag = "kind", content = "message")]
pub enum RequiredAction {
    Ok,
    NeedConfirm(String),
    ShowError(String),
}

impl RequiredAction {
    pub fn is_ok(&self) -> bool {
        match self {
            RequiredAction::Ok => true,
            RequiredAction::NeedConfirm(_) => false,
            RequiredAction::ShowError(_) => false,
        }
    }

    pub fn aggregate<T>(
        actions: &[T],
        confirm_aggregator: impl FnOnce(&[&String]) -> String,
    ) -> RequiredAction
    where
        T: AsRef<Self>,
    {
        let mut confirm_messages = Vec::new();
        for result in actions {
            let result = result.as_ref();
            match result {
                RequiredAction::ShowError(_) => return result.clone(),
                RequiredAction::NeedConfirm(message) => {
                    confirm_messages.push(message);
                }
                RequiredAction::Ok => (),
            }
        }

        if !confirm_messages.is_empty() {
            return RequiredAction::NeedConfirm(confirm_aggregator(&confirm_messages));
        }

        RequiredAction::Ok
    }

    pub fn aggregate_no_cofirm<T>(actions: &[T]) -> RequiredAction
    where
        T: AsRef<Self>,
    {
        let result = Self::aggregate(actions, |_| String::new());
        if let RequiredAction::NeedConfirm(_) = result {
            return RequiredAction::Ok;
        }

        result
    }
}

impl AsRef<RequiredAction> for RequiredAction {
    fn as_ref(&self) -> &RequiredAction {
        self
    }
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

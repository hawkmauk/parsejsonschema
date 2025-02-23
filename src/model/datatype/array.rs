use serde_json::Value;

use crate::model::DatatypeKind;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Array {
    pub datatype: DatatypeKind,
}

impl Array {
    pub fn from_definition(definition: &Value) -> Result<Self, String> {

        let datatype = super::from_definition(definition)?;
        Ok(Array { datatype })
    }
}
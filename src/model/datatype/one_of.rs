use serde_json::Value;

use crate::model::DatatypeKind;


#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct OneOf {
    pub datatype: DatatypeKind,
}

impl OneOf {
    pub fn from_definition(definition: &Vec<Value>) -> Result<Self, String> {

        // Find the non-null element and create the datatype
        let non_null_definition = // first element of the oneOf array
            definition.first().ok_or("oneOf array is empty".to_string())?;
        let datatype = super::from_definition(non_null_definition)?;

        Ok(OneOf { datatype })
    }
}
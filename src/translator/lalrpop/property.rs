use crate::model::Property;
use super::translate_datatype;

pub fn translate(p: &Property) -> String {

    let field_type;

    if let Some(format) = &p.format {
        field_type = match format.as_str() {
            // https://json-schema.org/understanding-json-schema/reference/type
            "date-time" => "chrono::DateTime".to_string(),
            "time" => "chrono::NaiveTime".to_string(),
            "date" => "chrono::NaiveDate".to_string(),
            "duration" => "std::time::Duration".to_string(),
            "email" => "serde_email::Email".to_string(),
            "idn-email" => "String".to_string(),
            "hostname" => "String".to_string(),
            "idn-hostname" => "String".to_string(),
            "ipv4" => "std::net::Ipv4Addr".to_string(),
            "ipv6" => "std::net::Ipv6Addr".to_string(),
            "uuid" => "uuid::Uuid".to_string(),
            "uri" => "http::Uri".to_string(),
            "uri-reference" => "String".to_string(),
            "uri-template" => "String".to_string(),
            "iri" => "String".to_string(),
            "iri-reference" => "String".to_string(),
            "json-pointer" => "String".to_string(),
            "relative-json-pointer" => "String".to_string(),
            "regex" => "regex::Regex".to_string(),
            // fallback to the datatype
            _ => translate_datatype(p.datatype.as_ref().unwrap()),
        }
    } else {
        field_type = translate_datatype(p.datatype.as_ref().unwrap());
    }

    //put it all together
    format!("{}: {}", p.name, field_type )
}

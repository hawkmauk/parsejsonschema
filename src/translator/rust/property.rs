use super::translate_datatype;
use crate::{model::{DatatypeKind, Property}, util::sanitize_field_name};

pub fn interface() -> String {
    String::from("__INTERFACE__")
}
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

    if p.value == Some(interface()) {
        format!(
            "    #[serde(flatten)]
    pub {}: {}",
            sanitize_field_name(&p.name), field_type
        )
    } else {
        let default_value;
        if p.value.is_some() {
            // default value will call a default function that
            //is defined in the defaults() method below
            default_value = format!(", default = \"default_{}\"", p.name);
        } else if field_type == "uuid::Uuid" {
            default_value = ", default = \"uuid::Uuid::new_v4\"".to_string();
        } else if field_type == "chrono::DateTime" {
            default_value = ", default = \"chrono::Utc::now\"".to_string();
        } else {
            default_value = String::new();
        }

        //put it all together
        format!(
            "    #[serde(rename = \"{}\"{})]
    pub {}: {}",
            p.original_name, default_value, sanitize_field_name(&p.name), field_type
        )
    }
}

pub fn defaults(p: &Property) -> Option<String> {
    if p.value.is_some() && p.value != Some(interface()) {
        let mut code = String::new();
        let fn_name = format!("default_{}", p.name); // Generates function name
        let parser;

        match &p.datatype {
            Some(DatatypeKind::BaseFormat(base)) => match base.datatype.as_str() {
                "string" => {
                    parser = format!("\"{}\".to_string()", p.value.as_ref().unwrap());
                }
                "integer" => {
                    parser = format!(
                        "\"{}\".parse().expect(\"Failed to parse integer\")",
                        p.value.as_ref().unwrap()
                    );
                }
                "boolean" => {
                    parser = format!("matches!(\"{}\".to_lowercase().as_str(), \"true\" | \"1\" | \"yes\" | \"on\")", p.value.as_ref().unwrap());
                }
                "number" => {
                    parser = format!(
                        "\"{}\".parse().expect(\"Failed to parse float\")",
                        p.value.as_ref().unwrap()
                    );
                }
                _ => {
                    // default to trying to convert to string
                    parser = format!("\"{}\".to_string()", p.value.as_ref().unwrap());
                }
            },
            Some(DatatypeKind::Array(_)) => {
                parser = format!(
                    "\"serde_json::from_str(\"{}\").expect(\"Failed to parse array\")\"",
                    p.value.as_ref().unwrap()
                );
            }
            Some(DatatypeKind::OneOf(_)) => {
                parser = format!("\"{}\".to_string()", p.value.as_ref().unwrap());
            }
            Some(DatatypeKind::Ref(_)) => {
                parser = format!("\"{}\".to_string()", p.value.as_ref().unwrap());
            }
            _ => {
                parser = format!("\"{}\".to_string()", p.value.as_ref().unwrap());
            }
        }

        // Generate the function code
        code.push_str(&format!(
            "fn {}() -> {} {{\n    {}\n}}\n",
            fn_name,
            translate_datatype(p.datatype.as_ref().unwrap()),
            parser
        ));

        Some(code)
    } else {
        None
    }
}

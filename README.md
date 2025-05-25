# ParseJSONSchema

A Rust command-line tool that generates Rust code from JSON Schema files with advanced support for complex schema patterns including `anyOf`, `oneOf`, and schema references.

## Features

- **JSON Schema to Rust Code Generation**: Converts JSON Schema definitions into idiomatic Rust structs and enums
- **Advanced Schema Pattern Support**: 
  - Handles `anyOf` patterns with composition and inheritance-like behavior
  - Supports `oneOf` patterns as Rust `Option` types
  - Resolves schema references (`$ref`) and comments (`$comment`)
- **Flexible Output Options**:
  - Snake_case field naming with `#[serde(rename = "...")]` attributes
  - Optional builder pattern generation
  - Configurable identity traits for reference handling
- **Smart Type Resolution**: Automatically resolves `serde_json::Value` to concrete types based on schema definitions
- **Composition Support**: Reduces duplication by identifying shared element sets and creating abstract elements

## Installation

### Prerequisites

- Rust 1.70+ (2021 edition)
- Cargo

### Build from Source

```bash
git clone <repository-url>
cd parsejsonschema
cargo build --release
```

The binary will be available at `target/release/parsejsonschema`.

## Usage

### Basic Usage

```bash
parsejsonschema --schema <path-to-schema.json> --output <output-directory>
```

### Command Line Options

| Option | Short | Description | Default |
|--------|-------|-------------|---------|
| `--schema` | `-s` | Path to the input JSON schema file | Required |
| `--output` | `-o` | Output directory for generated Rust files | `./temp` |
| `--format` | `-f` | Output format (currently only `rust`) | `rust` |
| `--with-composition` | | Use composition for `anyOf` properties | `false` |
| `--with-builder` | | Generate builder pattern for structs | `false` |
| `--embed-references` | | Embed references instead of using UUID references | `false` |
| `--identity` | | Identity property name for elements | `id` |
| `--identity-trait` | | Name of the Identity trait for references | `Identity` |
| `--model-object` | | Name of the ModelObject trait | `ModelObject` |

### Examples

#### Basic Schema Conversion

```bash
# Convert a simple JSON schema to Rust code
parsejsonschema --schema ./schemas/user.json --output ./generated
```

#### Advanced Usage with Composition

```bash
# Generate code with composition support and builder patterns
parsejsonschema \
  --schema ./schemas/complex.json \
  --output ./src/models \
  --with-composition \
  --with-builder \
  --identity-trait "Identifiable"
```

#### Working with Large Schemas

```bash
# Process large schemas like KerML or SysML
parsejsonschema \
  --schema ./test/kerml.json \
  --output ./generated/kerml \
  --with-composition \
  --embed-references
```

## Schema Pattern Handling

### anyOf Pattern Transformation

The tool intelligently handles `anyOf` patterns by:

1. **Extracting Base Properties**: Finds the `object` type within `anyOf` and promotes its properties to the parent element
2. **Creating Composition Relationships**: Converts `$ref` entries in `anyOf` to composition relationships
3. **Reducing Duplication**: Replaces matching property sets with single typed properties

**Example Transformation:**

Input JSON Schema:
```json
{
  "AnyOfElement": {
    "$id": "https://example.com/AnyOfElement",
    "anyOf": [
      {
        "type": "object",
        "properties": {
          "@id": { "type": "string", "format": "uuid" },
          "@type": { "type": "string", "const": "Element" }
        }
      },
      {
        "$ref": "https://example.com/AnotherElement"
      }
    ]
  }
}
```

#### Generated Rust Code:


```rust
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AnyOfElement {
    #[serde(rename = "@id")]
    pub id: String,
    
    #[serde(rename = "@type")]
    pub element_type: String
}
```

```rust
// Auto-generated. Do not modify.

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AnyOfElementKind {
   AnyOfElement(Box<crate::identity::AnyOfElementIdentity>),
   AnotherElement(Box<crate::identity::AnotherElementIdentity>)
}
```

### oneOf Pattern Support

`oneOf` patterns are converted to Rust `Option` types, using the first child as the base type.

### Reference Resolution

Schema references (`$ref`) are resolved to:
- Direct type references when `--embed-references` is used
- UUID-based references with Identity traits when using composition mode

## Generated Code Features

### Serde Integration

All generated structs include:
- `#[derive(Serialize, Deserialize, Debug, Clone)]`
- Proper field renaming with `#[serde(rename = "...")]`
- Snake_case Rust field names with original JSON property names preserved

### Builder Pattern (Optional)

When `--with-builder` is enabled, generates builder structs for easy object construction:

```rust
let element = AnyOfElementBuilder::new()
    .id("123e4567-e89b-12d3-a456-426614174000".to_string())
    .element_type("Element".to_string())
    .build();
```

### Identity Traits (Optional)

When using composition mode, generates identity traits for reference handling:

```rust
pub trait Identity {
    fn id(&self) -> &str;
}
```

## Dependencies

- `clap` (4.5.26) - Command-line argument parsing
- `serde` (1.0.217) - Serialization framework
- `serde_json` (1.0.135) - JSON support
- `regex` (1.11.1) - Pattern matching
- `lazy_static` (1.5.0) - Static initialization

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

[Add your license information here]

## Examples

The `test/` directory contains example schemas:
- `kerml.json` - KerML (Kernel Modeling Language) schema
- `sysml2.json` - SysML v2 schema

These can be used to test the tool's capabilities with complex, real-world schemas.

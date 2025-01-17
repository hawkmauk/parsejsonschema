mod cli;
mod model;
mod schema;
mod element_transformer;
mod rules;
mod writer;
mod util;

use cli::Args;
use model::SchemaModel;
use schema::Schema;
use element_transformer::ElementTransformer;
use writer::ModelWriter;

fn main() {
    // Parse command-line arguments
    let args = Args::parse_args();

    // Get absolute paths
    let schema_path = args.schema_absolute();
    let output_path = args.output_absolute();

    println!("Schema path: {}", schema_path.display());
    println!("Output path: {}", output_path.display());

    // Load the schema
    let schema = match Schema::load_from_file(&schema_path) {
        Ok(schema) => schema,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    // Build the schema model
    let mut model = match SchemaModel::from_schema(&schema.root) {
        Ok(model) => model,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    // Initialize the transformer
    let mut transformer = ElementTransformer::new();

    // Add transformation rules
    transformer.add_rule(Box::new(rules::any_of::AnyOfRule::new()));

    // Apply the transformation rules
    transformer.apply_rules(&mut model);

    // write the extracted model elements
    let writer = ModelWriter::new();
    match writer.write_model(&model, &output_path) {
        Ok(_) => println!("Model written to {}", output_path.display()),
        Err(e) => eprintln!("Error: {}", e),
    }
    
}

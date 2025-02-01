mod cli;
mod directory;
mod schema;
mod model;
mod translator;
mod util;
mod writer;

use cli::Args;
use model::Model;
use schema::Schema;
use writer::{LibWriter, ModelWriter, CargoWriter};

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
    let root_schema = schema
        .root
        .get("$schema")
        .ok_or_else(|| {
            eprintln!("Error: Missing 'schema' field in the root object.");
            return;
        })
        .ok()
        .unwrap()
        .as_str()
        .unwrap();

    let name = schema_path.file_stem().and_then(|f| f.to_str()).unwrap();
    
    let model = match Model::from_definition(root_schema, name, schema.root.clone()) {
        Ok(model) => model,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };

    let src_dir = &output_path.join("src");

    // Write the extracted model elements
    let model_writer = ModelWriter::new();
    match model_writer.write(&model, &src_dir) {
        Ok(_) => println!("Model written to {}", src_dir.display()),
        Err(e) => eprintln!("Error: {}", e),
    };

    // Write the lib file to the output directory
    let lib_writer = LibWriter::new();
    match lib_writer.write( &model, &src_dir) {
        Ok(_) => println!("Lib written to {}", src_dir.display()),
        Err(e) => eprintln!("Error: {}", e),
    };

    // Write the cargo.toml file to the output directory
    let cargo_writer = CargoWriter::new(&model.name);
    match cargo_writer.write( &output_path) {
        Ok(_) => println!("Cargo.toml written to {}", src_dir.display()),
        Err(e) => eprintln!("Error: {}", e),
    };
}

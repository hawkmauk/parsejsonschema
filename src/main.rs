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
use writer::{Writer, RustWriter};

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

    println!("Writing model: {}", model.id);
    match args.format {
        cli::OutputFormat::Rust => {
            let rust_writer = RustWriter::new(args, model, output_path.clone());
            match rust_writer.write() {
                Ok(_) => println!("Schema written to {}", output_path.display()),
                Err(e) => eprintln!("Error: {}", e),
            };
        },
        cli::OutputFormat::Lalrpop => {
            let lalrpop_writer = writer::LalrpopWriter::new(args, model, output_path.clone());
            match lalrpop_writer.write() {
                Ok(_) => println!("Schema written to {}", output_path.display()),
                Err(e) => eprintln!("Error: {}", e),
            };
        },
    }


}

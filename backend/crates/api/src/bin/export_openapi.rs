//! Prints the API description. `npm run api:generate` in the frontend uses it.

fn main() -> serde_json::Result<()> {
    println!("{}", api::openapi_document()?);
    Ok(())
}

//! Prints the OpenAPI spec for the server as JSON

fn main() {
    let spec = grooves_server::routes::openapi()
        .to_pretty_json()
        .expect("failed to serialize openapi spec");

    println!("{spec}");
}

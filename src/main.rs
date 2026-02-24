use crate::error::Error;

mod anki;
mod data_dragon;
mod error;

#[tokio::main]
async fn main() -> Result<(), Error> {
    Ok(())
}

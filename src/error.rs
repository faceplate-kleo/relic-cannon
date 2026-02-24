use crate::data_dragon::error::DataDragonError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Unimplemented: {0}")]
    Unimplemented(String),

    #[error("Data Dragon: {0}")]
    DataDragon(#[from] DataDragonError),
}

use crate::data_dragon::error::DataDragonError;
use crate::data_dragon::models::{Champion, Item};
use arkiv::Archive;

type Region = String;
pub struct Bundle {
    archive: Option<Archive>,

    champion: Vec<Champion>,
    item: Vec<Item>,
}

impl TryFrom<Archive> for Bundle {
    type Error = DataDragonError;

    fn try_from(value: Archive) -> Result<Self, Self::Error> {
        // TODO unpack here
        Ok(Self {
            archive: Some(value),
            champion: Vec::new(),
            item: Vec::new(),
        })
    }
}
